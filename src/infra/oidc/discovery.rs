//! The provider's discovery document, fetched lazily and checked against our issuer.

use serde::Deserialize;
use tokio::sync::OnceCell;

use super::OidcSettings;
use crate::domain::AuthError;

const DISCOVERY_PATH: &str = "/.well-known/openid-configuration";

#[derive(Debug, Clone, Deserialize)]
pub struct Metadata {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub jwks_uri: String,
    pub end_session_endpoint: Option<String>,
    pub revocation_endpoint: Option<String>,
    #[serde(default)]
    pub code_challenge_methods_supported: Vec<String>,
    #[serde(default)]
    pub authorization_response_iss_parameter_supported: bool,
}

/// Caches the document after the first successful fetch; failures are retried next time,
/// so Temgi can start before Keycloak is up.
#[derive(Default)]
pub struct Discovery {
    cell: OnceCell<Metadata>,
}

impl Discovery {
    pub async fn get(
        &self,
        http: &reqwest::Client,
        settings: &OidcSettings,
    ) -> Result<&Metadata, AuthError> {
        self.cell.get_or_try_init(|| fetch(http, settings)).await
    }
}

async fn fetch(http: &reqwest::Client, settings: &OidcSettings) -> Result<Metadata, AuthError> {
    let base = settings.internal_url.as_deref().unwrap_or(&settings.issuer);
    let url = format!("{}{DISCOVERY_PATH}", base.trim_end_matches('/'));
    let metadata: Metadata = get_json(http, &url).await?;
    if metadata.issuer != settings.issuer {
        return Err(unavailable(format!(
            "discovery issuer {:?} differs from OIDC_ISSUER {:?}",
            metadata.issuer, settings.issuer
        )));
    }
    if !metadata
        .code_challenge_methods_supported
        .iter()
        .any(|m| m == "S256")
    {
        return Err(unavailable("provider does not advertise PKCE S256".into()));
    }
    Ok(metadata)
}

pub async fn get_json<T: serde::de::DeserializeOwned>(
    http: &reqwest::Client,
    url: &str,
) -> Result<T, AuthError> {
    let response = http
        .get(url)
        .header("accept", "application/json")
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| unavailable(format!("could not load {url}: {e}")))?;
    response
        .json()
        .await
        .map_err(|e| unavailable(format!("malformed JSON at {url}: {e}")))
}

pub fn unavailable(detail: String) -> AuthError {
    tracing::warn!(%detail, "identity provider unavailable");
    AuthError::ProviderUnavailable(detail)
}
