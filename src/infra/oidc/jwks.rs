//! The provider's signing keys. An unknown `kid` may mean the keys rotated, so the set is
//! fetched again, but at most once per `MIN_REFRESH` so random kids can't hammer Keycloak.

use std::time::{Duration, Instant};

use jsonwebtoken::{
    Algorithm, DecodingKey,
    jwk::{Jwk, PublicKeyUse},
};
use serde::Deserialize;
use tokio::sync::Mutex;

use super::discovery::{get_json, unavailable};
use crate::domain::AuthError;

const MIN_REFRESH: Duration = Duration::from_secs(60);

/// Asymmetric algorithms only: HS256 would let anyone who knows a public key forge tokens.
pub const SIGNING_ALGORITHMS: [Algorithm; 3] =
    [Algorithm::RS256, Algorithm::PS256, Algorithm::ES256];

struct Key {
    kid: String,
    jwk: Jwk,
}

#[derive(Default)]
pub struct Jwks {
    state: Mutex<Option<(Vec<Key>, Instant)>>,
}

#[derive(Deserialize)]
struct JwkSetDoc {
    keys: Vec<serde_json::Value>,
}

impl Jwks {
    /// The signing key with this `kid`, usable with `alg`; `NotAuthenticated` when none is.
    pub async fn key(
        &self,
        http: &reqwest::Client,
        jwks_uri: &str,
        kid: &str,
        alg: Algorithm,
    ) -> Result<DecodingKey, AuthError> {
        let mut state = self.state.lock().await;
        let stale = state
            .as_ref()
            .is_none_or(|(_, at)| at.elapsed() >= MIN_REFRESH);
        let found = state.as_ref().and_then(|(keys, _)| find(keys, kid, alg));
        if let Some(key) = found {
            return Ok(key);
        }
        if !stale {
            return Err(AuthError::NotAuthenticated);
        }
        let keys = load(http, jwks_uri).await?;
        let found = find(&keys, kid, alg);
        *state = Some((keys, Instant::now()));
        found.ok_or(AuthError::NotAuthenticated)
    }
}

fn find(keys: &[Key], kid: &str, alg: Algorithm) -> Option<DecodingKey> {
    keys.iter()
        .filter(|k| k.kid == kid)
        .filter(|k| match k.jwk.common.key_algorithm {
            Some(key_alg) => same_name(&key_alg, &alg),
            None => true,
        })
        .find_map(|k| DecodingKey::from_jwk(&k.jwk).ok())
}

/// `KeyAlgorithm` and `Algorithm` are different enums with the same JSON names.
fn same_name(a: &impl serde::Serialize, b: &impl serde::Serialize) -> bool {
    serde_json::to_value(a).ok() == serde_json::to_value(b).ok()
}

/// Keeps signature keys that parse; Keycloak also lists encryption keys (RSA-OAEP).
async fn load(http: &reqwest::Client, jwks_uri: &str) -> Result<Vec<Key>, AuthError> {
    let doc: JwkSetDoc = get_json(http, jwks_uri).await?;
    let keys: Vec<Key> = doc
        .keys
        .into_iter()
        .filter_map(|v| serde_json::from_value::<Jwk>(v).ok())
        .filter(|jwk| !matches!(jwk.common.public_key_use, Some(PublicKeyUse::Encryption)))
        .filter_map(|jwk| {
            Some(Key {
                kid: jwk.common.key_id.clone()?,
                jwk,
            })
        })
        .collect();
    if keys.is_empty() {
        return Err(unavailable(format!(
            "{jwks_uri} has no usable signing keys"
        )));
    }
    Ok(keys)
}
