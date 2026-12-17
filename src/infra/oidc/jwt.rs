//! Decoding and checking a JWT against the provider's keys.

use jsonwebtoken::{Validation, decode, decode_header};
use serde::Deserialize;

use super::jwks::{Jwks, SIGNING_ALGORITHMS};
use crate::domain::{AuthError, IdentityClaims};

/// Tolerated clock difference between Temgi and Keycloak.
const CLOCK_SKEW_SECONDS: u64 = 30;

#[derive(Debug, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub name: Option<String>,
    pub preferred_username: Option<String>,
    pub nonce: Option<String>,
    pub azp: Option<String>,
    pub aud: serde_json::Value,
    #[serde(default)]
    pub groups: Vec<String>,
    #[serde(default)]
    pub realm_access: Option<RealmAccess>,
}

#[derive(Debug, Default, Deserialize)]
pub struct RealmAccess {
    #[serde(default)]
    pub roles: Vec<String>,
}

impl Claims {
    pub fn identity(self) -> IdentityClaims {
        IdentityClaims {
            sub: self.sub,
            name: self.name,
            preferred_username: self.preferred_username,
            groups: self.groups,
            roles: self.realm_access.map(|r| r.roles).unwrap_or_default(),
        }
    }

    pub fn audiences(&self) -> usize {
        match &self.aud {
            serde_json::Value::Array(a) => a.len(),
            _ => 1,
        }
    }
}

/// Checks signature (allowed algorithms only), `iss`, `aud`, `exp` and that `sub` is present.
/// `extra_required` adds claims that must exist, e.g. `iat` for ID tokens.
pub async fn verify(
    token: &str,
    jwks: &Jwks,
    http: &reqwest::Client,
    jwks_uri: &str,
    issuer: &str,
    audience: &str,
    extra_required: &[&str],
) -> Result<Claims, AuthError> {
    let header = decode_header(token).map_err(|_| AuthError::NotAuthenticated)?;
    if !SIGNING_ALGORITHMS.contains(&header.alg) {
        return Err(AuthError::NotAuthenticated);
    }
    let kid = header.kid.ok_or(AuthError::NotAuthenticated)?;
    let key = jwks.key(http, jwks_uri, &kid, header.alg).await?;
    let mut validation = Validation::new(header.alg);
    validation.leeway = CLOCK_SKEW_SECONDS;
    validation.set_issuer(&[issuer]);
    validation.set_audience(&[audience]);
    let mut required = vec!["iss", "sub", "aud", "exp"];
    required.extend_from_slice(extra_required);
    validation.set_required_spec_claims(&required);
    decode::<Claims>(token, &key, &validation)
        .map(|data| data.claims)
        .map_err(|e| {
            tracing::debug!(error = %e, "token rejected");
            AuthError::NotAuthenticated
        })
}
