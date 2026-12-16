//! Checks TURN credentials of the form `"<unix expiry>:<user id>"` (see `credentials.rs`).
//! The built-in `LongTermAuthHandler` of the `turn` crate accepts only a bare timestamp.

use std::net::SocketAddr;
use std::sync::Arc;

use turn::auth::{AuthHandler, generate_auth_key};

use super::credentials::TurnSecret;
use crate::domain::Clock;

/// Why a username was refused; never includes the secret.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    Malformed,
    Expired,
}

/// The user id of a well-formed, unexpired username.
pub fn check_username(username: &str, now: i64) -> Result<&str, Refused> {
    let (expiry, user_id) = username.split_once(':').ok_or(Refused::Malformed)?;
    let expiry: i64 = expiry.parse().map_err(|_| Refused::Malformed)?;
    if user_id.is_empty() {
        return Err(Refused::Malformed);
    }
    if expiry <= now {
        return Err(Refused::Expired);
    }
    Ok(user_id)
}

/// Gives the TURN server the key of a valid username; a wrong password then fails the
/// message-integrity check inside the crate.
pub struct EphemeralAuth {
    pub secret: TurnSecret,
    pub clock: Arc<dyn Clock>,
}

impl AuthHandler for EphemeralAuth {
    fn auth_handle(
        &self,
        username: &str,
        realm: &str,
        src_addr: SocketAddr,
    ) -> Result<Vec<u8>, turn::Error> {
        match check_username(username, self.clock.now().timestamp()) {
            Ok(user_id) => {
                tracing::debug!(user_id, client = %src_addr, "TURN request");
                let password = self.secret.password(username);
                Ok(generate_auth_key(username, realm, &password))
            }
            Err(reason) => {
                tracing::warn!(?reason, client = %src_addr, "TURN credentials refused");
                Err(turn::Error::Other(format!(
                    "credentials refused: {reason:?}"
                )))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_valid_username_yields_the_user_id() {
        assert_eq!(check_username("2000:ala-id", 1000), Ok("ala-id"));
        assert_eq!(check_username("2000:a:b", 1000), Ok("a:b"));
    }

    /// T9: expired, missing colon, bad expiry or empty user id.
    #[test]
    fn bad_usernames_are_refused() {
        assert_eq!(check_username("1000:ala-id", 1000), Err(Refused::Expired));
        assert_eq!(check_username("999:ala-id", 1000), Err(Refused::Expired));
        assert_eq!(check_username("2000", 1000), Err(Refused::Malformed));
        assert_eq!(check_username("soon:ala-id", 1000), Err(Refused::Malformed));
        assert_eq!(check_username("2000:", 1000), Err(Refused::Malformed));
        assert_eq!(check_username("", 1000), Err(Refused::Malformed));
    }
}
