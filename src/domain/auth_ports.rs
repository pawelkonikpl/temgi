//! Contracts the authentication use cases depend on; `infra` implements them.

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use super::{AuthError, IdentityClaims, LoginTransaction, Session, TokenSet};

/// The OpenID Connect provider (Keycloak) seen from the login flow.
#[async_trait]
pub trait IdentityProvider: Send + Sync {
    /// The URL that starts Authorization Code + PKCE (S256) at the provider.
    async fn authorization_url(
        &self,
        state: &str,
        nonce: &str,
        code_challenge: &str,
    ) -> Result<String, AuthError>;
    /// RFC 9207: the `iss` of the authorization response must be ours; a missing one is
    /// accepted only when the provider does not advertise sending it.
    async fn is_expected_issuer(&self, iss: Option<&str>) -> Result<bool, AuthError>;
    /// Exchanges the authorization code; `LoginFailed` when the provider refuses it.
    async fn exchange_code(&self, code: &str, code_verifier: &str) -> Result<TokenSet, AuthError>;
    /// Checks signature, issuer, audience, expiry and nonce; `LoginFailed` when any fails.
    async fn validate_id_token(
        &self,
        id_token: &str,
        nonce: &str,
    ) -> Result<IdentityClaims, AuthError>;
    /// RP-initiated logout URL, when the provider has an end-session endpoint.
    async fn end_session_url(&self, id_token_hint: &str) -> Result<Option<String>, AuthError>;
    /// RFC 7009 revocation; does nothing when the provider has no revocation endpoint.
    async fn revoke_refresh_token(&self, refresh_token: &str) -> Result<(), AuthError>;
}

/// Verifies access tokens sent as `Authorization: Bearer` (scripts, MCP clients).
#[async_trait]
pub trait TokenVerifier: Send + Sync {
    /// `NotAuthenticated` for any invalid token; `ProviderUnavailable` when keys can't load.
    async fn verify_access_token(&self, token: &str) -> Result<IdentityClaims, AuthError>;
}

/// Storage of sessions and login transactions. Expiry is the service's decision.
pub trait SessionStore: Send + Sync {
    fn insert_session(&self, id: &str, session: Session);
    fn session(&self, id: &str) -> Option<Session>;
    fn touch_session(&self, id: &str, at: DateTime<Utc>);
    fn remove_session(&self, id: &str) -> Option<Session>;
    fn insert_login(&self, id: &str, login: LoginTransaction);
    /// Removes and returns the login, so a callback can use it only once.
    fn take_login(&self, id: &str) -> Option<LoginTransaction>;
    /// Drops sessions and logins for which `keep` says false.
    fn retain(
        &self,
        keep_session: &dyn Fn(&Session) -> bool,
        keep_login: &dyn Fn(&LoginTransaction) -> bool,
    );
}

/// The current time, injectable so expiry can be tested.
pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}
