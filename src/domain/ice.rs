//! ICE servers handed to browsers for huddles (`.github/task/turn.md`).

use serde::Serialize;

use super::CurrentUser;

/// One entry of `RTCPeerConnection`'s `iceServers`; TURN entries carry credentials.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IceServer {
    pub urls: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential: Option<String>,
}

impl IceServer {
    /// A STUN-only entry without credentials.
    pub fn open(urls: Vec<String>) -> Self {
        Self {
            urls,
            username: None,
            credential: None,
        }
    }
}

/// Issues the ICE servers for one signed-in user. Implementations never fail: without TURN
/// they return the STUN servers only. Credentials are short-lived and tied to `user.id`.
pub trait IceCredentials: Send + Sync {
    fn ice_servers(&self, user: &CurrentUser) -> Vec<IceServer>;
}
