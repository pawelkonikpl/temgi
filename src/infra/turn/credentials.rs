//! Short-lived TURN credentials in coturn's `use-auth-secret` format:
//! `username = "<unix expiry>:<user id>"`, `credential = base64(HMAC-SHA1(secret, username))`.

use std::sync::Arc;
use std::time::Duration;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use hmac::{Hmac, KeyInit, Mac};
use sha1::Sha1;

use crate::domain::{Clock, CurrentUser, IceCredentials, IceServer};

/// The shared secret; never logged or sent to browsers.
#[derive(Clone)]
pub struct TurnSecret(Arc<str>);

impl TurnSecret {
    pub fn new(secret: &str) -> Self {
        Self(secret.into())
    }

    /// `base64(HMAC-SHA1(secret, username))`, the password of `username`.
    pub fn password(&self, username: &str) -> String {
        let mut mac = Hmac::<Sha1>::new_from_slice(self.0.as_bytes()).expect("HMAC takes any key");
        mac.update(username.as_bytes());
        BASE64_STANDARD.encode(mac.finalize().into_bytes())
    }
}

impl std::fmt::Debug for TurnSecret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TurnSecret(***)")
    }
}

/// TURN part of the ICE configuration.
#[derive(Clone)]
pub struct TurnIssuer {
    pub secret: TurnSecret,
    pub urls: Vec<String>,
    pub ttl: Duration,
    pub clock: Arc<dyn Clock>,
}

impl TurnIssuer {
    /// Credentials of `user_id`, valid for `ttl` from now.
    pub fn issue(&self, user_id: &str) -> IceServer {
        let expiry = self.clock.now().timestamp() + self.ttl.as_secs() as i64;
        let username = format!("{expiry}:{user_id}");
        IceServer {
            urls: self.urls.clone(),
            credential: Some(self.secret.password(&username)),
            username: Some(username),
        }
    }
}

/// STUN servers for everyone, plus a TURN entry with fresh credentials when TURN is on.
pub struct ConfiguredIce {
    pub stun: Vec<String>,
    pub turn: Option<TurnIssuer>,
}

impl IceCredentials for ConfiguredIce {
    fn ice_servers(&self, user: &CurrentUser) -> Vec<IceServer> {
        let mut servers = Vec::new();
        if !self.stun.is_empty() {
            servers.push(IceServer::open(self.stun.clone()));
        }
        if let Some(turn) = &self.turn {
            servers.push(turn.issue(&user.id));
        }
        servers
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};

    use super::*;

    struct FixedClock(i64);

    impl Clock for FixedClock {
        fn now(&self) -> DateTime<Utc> {
            DateTime::from_timestamp(self.0, 0).unwrap()
        }
    }

    fn user(id: &str) -> CurrentUser {
        CurrentUser {
            id: id.into(),
            name: "Ala Nowak".into(),
            username: "ala".into(),
            ..Default::default()
        }
    }

    fn ice(turn: bool) -> ConfiguredIce {
        ConfiguredIce {
            stun: vec!["stun:stun.example:3478".into()],
            turn: turn.then(|| TurnIssuer {
                secret: TurnSecret::new("0123456789abcdef0123456789abcdef"),
                urls: vec!["turn:203.0.113.7:3478?transport=udp".into()],
                ttl: Duration::from_secs(3600),
                clock: Arc::new(FixedClock(1_000_000)),
            }),
        }
    }

    #[test]
    fn without_turn_only_stun_is_offered() {
        assert_eq!(
            ice(false).ice_servers(&user("ala-id")),
            vec![IceServer::open(vec!["stun:stun.example:3478".into()])]
        );
    }

    /// T2: the expected value is `printf '1003600:ala-id' | openssl dgst -sha1 -hmac
    /// 0123456789abcdef0123456789abcdef -binary | base64`.
    #[test]
    fn turn_credentials_match_an_independent_hmac() {
        let servers = ice(true).ice_servers(&user("ala-id"));
        let turn = &servers[1];
        assert_eq!(turn.username.as_deref(), Some("1003600:ala-id"));
        assert_eq!(
            turn.credential.as_deref(),
            Some("0tECF3XXRYpDaxsvAwKZ7R27Src=")
        );
    }

    /// T7: every user gets their own username.
    #[test]
    fn users_get_different_usernames() {
        let ice = ice(true);
        let a = ice.ice_servers(&user("ala-id"))[1].username.clone();
        let b = ice.ice_servers(&user("bartek-id"))[1].username.clone();
        assert_eq!(a.as_deref(), Some("1003600:ala-id"));
        assert_eq!(b.as_deref(), Some("1003600:bartek-id"));
    }

    #[test]
    fn the_secret_is_not_printed() {
        assert_eq!(
            format!("{:?}", TurnSecret::new("hunter2")),
            "TurnSecret(***)"
        );
    }
}
