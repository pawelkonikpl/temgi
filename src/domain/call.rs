//! Huddles: live calls bound to a channel. Media flows peer-to-peer (WebRTC);
//! the server only relays signaling messages between participants of one room.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::{DomainError, DomainResult};

/// Most participants one room accepts (every peer connects to every other one).
pub const MAX_PARTICIPANTS: usize = 6;
/// Largest signaling message the server accepts, in bytes.
pub const MAX_SIGNAL_BYTES: usize = 64 * 1024;
const MAX_NAME: usize = 40;

/// What a participant currently sends.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaState {
    pub mic: bool,
    pub cam: bool,
    pub sharing: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Participant {
    pub peer_id: Uuid,
    pub name: String,
    /// The signed-in user's id; lets the server check who is in a room. Not sent to peers.
    #[serde(skip)]
    pub user_id: String,
    #[serde(flatten)]
    pub state: MediaState,
}

/// Number of participants in one active room.
#[derive(Debug, Clone, Serialize)]
pub struct ActiveCall {
    pub channel: String,
    pub participants: usize,
}

/// Messages a client sends over the call socket.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    /// Any `name` sent by older clients is ignored: the server knows who is joining.
    Join {},
    /// `data` is an SDP description or ICE candidate; opaque to the server.
    Signal {
        to: Uuid,
        data: Value,
    },
    State(MediaState),
}

/// Messages the server sends over the call socket.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMsg {
    Welcome {
        peer_id: Uuid,
        peers: Vec<Participant>,
    },
    PeerJoined {
        peer: Participant,
    },
    PeerLeft {
        peer_id: Uuid,
    },
    Signal {
        from: Uuid,
        data: Value,
    },
    State {
        peer_id: Uuid,
        #[serde(flatten)]
        state: MediaState,
    },
    /// Transcription of the room was switched on or off (also sent right after `welcome`
    /// when it is on), so every participant sees it and records their own microphone.
    Transcription {
        on: bool,
        /// Display name of who switched it.
        by: String,
        transcript_id: Option<Uuid>,
    },
    Error {
        code: &'static str,
        message: String,
    },
}

impl ServerMsg {
    pub fn error(code: &'static str, message: impl Into<String>) -> Self {
        Self::Error {
            code,
            message: message.into(),
        }
    }

    /// The socket error for a domain error; `room_full` is the only conflict a call raises.
    pub fn from_domain(err: &DomainError) -> Self {
        let code = match err {
            DomainError::Validation(_) => "validation",
            DomainError::NotFound(_) => "not_found",
            DomainError::Conflict(_) => "room_full",
            DomainError::Forbidden(_) => "forbidden",
            DomainError::Unavailable(_) => "unavailable",
            DomainError::Internal(_) => "internal",
        };
        Self::error(code, err.to_string())
    }
}

/// Returns the trimmed display name, 1-40 characters.
pub fn validate_participant_name(name: &str) -> DomainResult<String> {
    let trimmed = name.trim();
    let len = trimmed.chars().count();
    if len == 0 || len > MAX_NAME {
        return Err(DomainError::Validation(format!(
            "name must be 1-{MAX_NAME} characters"
        )));
    }
    Ok(trimmed.to_string())
}
