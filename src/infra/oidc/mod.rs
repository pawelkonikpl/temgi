//! OpenID Connect adapter for Keycloak (or any OIDC provider): discovery, JWKS, the token
//! endpoint and JWT validation. Implements `IdentityProvider` and `TokenVerifier`.

mod discovery;
mod jwks;
mod jwt;
mod provider;

pub use provider::OidcProvider;

/// Where the provider is and who Temgi is to it.
#[derive(Debug, Clone)]
pub struct OidcSettings {
    /// Public issuer URL; must equal the `iss` of every token.
    pub issuer: String,
    /// Base URL Temgi itself uses to reach the provider (discovery), when it differs from
    /// `issuer`, e.g. `http://keycloak:8080/realms/temgi` inside docker compose.
    pub internal_url: Option<String>,
    pub client_id: String,
    pub client_secret: String,
    /// Audience every access token must carry (`temgi`).
    pub audience: String,
    pub redirect_uri: String,
    pub post_logout_redirect_uri: String,
}
