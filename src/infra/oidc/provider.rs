//! `OidcProvider`: the confidential client (login flow) and the access-token verifier.

use async_trait::async_trait;
use serde::Deserialize;

use super::OidcSettings;
use super::discovery::{Discovery, Metadata, unavailable};
use super::jwks::Jwks;
use super::jwt::verify;
use crate::domain::{AuthError, IdentityClaims, IdentityProvider, TokenSet, TokenVerifier};

const SCOPE: &str = "openid profile";

pub struct OidcProvider {
    settings: OidcSettings,
    http: reqwest::Client,
    discovery: Discovery,
    jwks: Jwks,
}

#[derive(Deserialize)]
struct TokenResponse {
    token_type: String,
    id_token: Option<String>,
    refresh_token: Option<String>,
}

impl OidcProvider {
    pub fn new(settings: OidcSettings) -> anyhow::Result<Self> {
        // Keycloak is reached directly, never through HTTP(S)_PROXY.
        let http = reqwest::Client::builder()
            .no_proxy()
            .timeout(std::time::Duration::from_secs(10))
            .build()?;
        Ok(Self {
            settings,
            http,
            discovery: Discovery::default(),
            jwks: Jwks::default(),
        })
    }

    async fn metadata(&self) -> Result<&Metadata, AuthError> {
        self.discovery.get(&self.http, &self.settings).await
    }

    /// `client_secret_post`: OAuth 2.1 prefers the credentials in the form body.
    async fn post_form(
        &self,
        url: &str,
        form: &[(&str, &str)],
    ) -> Result<reqwest::Response, AuthError> {
        let mut body = form.to_vec();
        body.push(("client_id", &self.settings.client_id));
        body.push(("client_secret", &self.settings.client_secret));
        self.http
            .post(url)
            .header("accept", "application/json")
            .form(&body)
            .send()
            .await
            .map_err(|e| unavailable(format!("could not reach {url}: {e}")))
    }
}

#[async_trait]
impl IdentityProvider for OidcProvider {
    async fn authorization_url(
        &self,
        state: &str,
        nonce: &str,
        code_challenge: &str,
    ) -> Result<String, AuthError> {
        let m = self.metadata().await?;
        let url = reqwest::Url::parse_with_params(
            &m.authorization_endpoint,
            &[
                ("response_type", "code"),
                ("client_id", &self.settings.client_id),
                ("redirect_uri", &self.settings.redirect_uri),
                ("scope", SCOPE),
                ("state", state),
                ("nonce", nonce),
                ("code_challenge", code_challenge),
                ("code_challenge_method", "S256"),
            ],
        )
        .map_err(|e| unavailable(format!("bad authorization endpoint: {e}")))?;
        Ok(url.into())
    }

    async fn is_expected_issuer(&self, iss: Option<&str>) -> Result<bool, AuthError> {
        let m = self.metadata().await?;
        Ok(match iss {
            Some(iss) => iss == m.issuer,
            None => !m.authorization_response_iss_parameter_supported,
        })
    }

    async fn exchange_code(&self, code: &str, code_verifier: &str) -> Result<TokenSet, AuthError> {
        let m = self.metadata().await?;
        let form = [
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", &self.settings.redirect_uri),
            ("code_verifier", code_verifier),
        ];
        let response = self.post_form(&m.token_endpoint, &form).await?;
        if !response.status().is_success() {
            tracing::warn!(status = %response.status(), "token endpoint refused the code");
            return Err(AuthError::LoginFailed("token_error"));
        }
        let tokens: TokenResponse = response
            .json()
            .await
            .map_err(|e| unavailable(format!("malformed token response: {e}")))?;
        if !tokens.token_type.eq_ignore_ascii_case("bearer") {
            return Err(AuthError::LoginFailed("token_error"));
        }
        Ok(TokenSet {
            id_token: tokens
                .id_token
                .ok_or(AuthError::LoginFailed("no_id_token"))?,
            refresh_token: tokens.refresh_token,
        })
    }

    async fn validate_id_token(
        &self,
        id_token: &str,
        nonce: &str,
    ) -> Result<IdentityClaims, AuthError> {
        let m = self.metadata().await?;
        let claims = verify(
            id_token,
            &self.jwks,
            &self.http,
            &m.jwks_uri,
            &m.issuer,
            &self.settings.client_id,
            &["iat"],
        )
        .await
        .map_err(|e| match e {
            AuthError::NotAuthenticated => AuthError::LoginFailed("invalid_id_token"),
            other => other,
        })?;
        let nonce_ok = claims
            .nonce
            .as_deref()
            .is_some_and(|n| crate::domain::constant_time_eq(n, nonce));
        if !nonce_ok {
            return Err(AuthError::LoginFailed("nonce_mismatch"));
        }
        if claims.audiences() > 1 && claims.azp.as_deref() != Some(&self.settings.client_id) {
            return Err(AuthError::LoginFailed("invalid_id_token"));
        }
        Ok(claims.identity())
    }

    async fn end_session_url(&self, id_token_hint: &str) -> Result<Option<String>, AuthError> {
        let m = self.metadata().await?;
        let Some(endpoint) = &m.end_session_endpoint else {
            return Ok(None);
        };
        let url = reqwest::Url::parse_with_params(
            endpoint,
            &[
                ("client_id", self.settings.client_id.as_str()),
                ("id_token_hint", id_token_hint),
                (
                    "post_logout_redirect_uri",
                    &self.settings.post_logout_redirect_uri,
                ),
            ],
        )
        .map_err(|e| unavailable(format!("bad end-session endpoint: {e}")))?;
        Ok(Some(url.into()))
    }

    async fn revoke_refresh_token(&self, refresh_token: &str) -> Result<(), AuthError> {
        let m = self.metadata().await?;
        let Some(endpoint) = &m.revocation_endpoint else {
            return Ok(());
        };
        let form = [
            ("token", refresh_token),
            ("token_type_hint", "refresh_token"),
        ];
        let response = self.post_form(endpoint, &form).await?;
        if !response.status().is_success() {
            return Err(unavailable(format!(
                "revocation returned {}",
                response.status()
            )));
        }
        Ok(())
    }
}

#[async_trait]
impl TokenVerifier for OidcProvider {
    async fn verify_access_token(&self, token: &str) -> Result<IdentityClaims, AuthError> {
        let m = self.metadata().await?;
        let claims = verify(
            token,
            &self.jwks,
            &self.http,
            &m.jwks_uri,
            &m.issuer,
            &self.settings.audience,
            &[],
        )
        .await?;
        Ok(claims.identity())
    }
}
