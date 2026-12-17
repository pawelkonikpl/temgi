//! A fake identity provider: the Bearer token is the demo user name (`ala`, `bartek`,
//! `celina`), so tests sign in without Keycloak. Groups and roles follow the demo realm:
//! Ala is an admin in `/developers`, Bartek is in `/developers`, Celina in `/design`. The browser login flow is not exercised here;
//! the Playwright suite covers it against the real Keycloak.

use async_trait::async_trait;
use temgi::domain::{AuthError, IdentityClaims, IdentityProvider, TokenSet, TokenVerifier};

pub struct FakeIdp;

/// Display names of the demo users, as in `keycloak/realm-temgi.json`.
pub fn display_name(user: &str) -> Option<&'static str> {
    match user {
        "ala" => Some("Ala Nowak"),
        "bartek" => Some("Bartek Wiśniewski"),
        "celina" => Some("Celina Kowalska"),
        _ => None,
    }
}

/// Group paths of the demo users, as in `keycloak/realm-temgi.json`.
pub fn groups(user: &str) -> &'static [&'static str] {
    match user {
        "ala" | "bartek" => &["/developers"],
        "celina" => &["/design"],
        _ => &[],
    }
}

/// Realm roles of the demo users.
pub fn roles(user: &str) -> &'static [&'static str] {
    match user {
        "ala" => &["admin", "default-roles-temgi"],
        _ => &["default-roles-temgi"],
    }
}

#[async_trait]
impl TokenVerifier for FakeIdp {
    async fn verify_access_token(&self, token: &str) -> Result<IdentityClaims, AuthError> {
        let name = display_name(token).ok_or(AuthError::NotAuthenticated)?;
        Ok(IdentityClaims {
            sub: format!("{token}-id"),
            name: Some(name.into()),
            preferred_username: Some(token.into()),
            groups: groups(token).iter().map(|g| g.to_string()).collect(),
            roles: roles(token).iter().map(|r| r.to_string()).collect(),
        })
    }
}

fn unused() -> AuthError {
    AuthError::ProviderUnavailable("the fake provider has no browser login".into())
}

#[async_trait]
impl IdentityProvider for FakeIdp {
    async fn authorization_url(&self, _: &str, _: &str, _: &str) -> Result<String, AuthError> {
        Err(unused())
    }
    async fn is_expected_issuer(&self, _: Option<&str>) -> Result<bool, AuthError> {
        Err(unused())
    }
    async fn exchange_code(&self, _: &str, _: &str) -> Result<TokenSet, AuthError> {
        Err(unused())
    }
    async fn validate_id_token(&self, _: &str, _: &str) -> Result<IdentityClaims, AuthError> {
        Err(unused())
    }
    async fn end_session_url(&self, _: &str) -> Result<Option<String>, AuthError> {
        Ok(None)
    }
    async fn revoke_refresh_token(&self, _: &str) -> Result<(), AuthError> {
        Ok(())
    }
}
