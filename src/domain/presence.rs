//! Presence: who has Temgi open right now and the status they chose.
//! Identity is the signed-in user: keyed by their Keycloak id, shown by their name.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{DomainError, DomainResult, validate_participant_name};

/// Largest presence message the server accepts, in bytes.
pub const MAX_PRESENCE_BYTES: usize = 4 * 1024;
const MAX_STATUS_TEXT: usize = 80;

/// What a user shows to others. `Huddle` is never chosen: it is derived from `in_huddle`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PresenceStatus {
    Online,
    Huddle,
    Focus,
    Away,
}

impl PresenceStatus {
    /// Sort group for lists: online and huddle first, then focus, then away.
    pub fn rank(self) -> u8 {
        match self {
            Self::Online | Self::Huddle => 0,
            Self::Focus => 1,
            Self::Away => 2,
        }
    }
}

/// A validated status sent by one connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresenceUpdate {
    /// One of `Online`, `Focus`, `Away`.
    pub status: PresenceStatus,
    /// Trimmed, 0-80 characters; empty means no description.
    pub text: String,
    pub in_huddle: bool,
}

/// One online user as others see them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PresenceUser {
    /// Keycloak `sub`: the key; two users may share a display name.
    pub id: String,
    pub name: String,
    /// Effective status: `huddle` when any connection is in a huddle.
    pub status: PresenceStatus,
    pub text: String,
    /// When the user's first current connection said hello.
    pub since: DateTime<Utc>,
}

/// Messages a client sends over the presence socket. Fields are validated after parsing,
/// so a bad status is a `validation` error rather than a parse error.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientPresenceMsg {
    /// Any `name` sent by older clients is ignored: the server knows who is connecting.
    Hello {
        status: String,
        #[serde(default)]
        text: String,
        #[serde(default)]
        in_huddle: bool,
    },
    Status {
        status: String,
        #[serde(default)]
        text: String,
        #[serde(default)]
        in_huddle: bool,
    },
    Ping,
}

/// Messages the server sends over the presence socket.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerPresenceMsg {
    Snapshot { users: Vec<PresenceUser> },
    Presence { user: PresenceUser },
    Offline { id: String, name: String },
    Pong,
    Error { code: &'static str, message: String },
}

impl ServerPresenceMsg {
    pub fn error(code: &'static str, message: impl Into<String>) -> Self {
        Self::Error {
            code,
            message: message.into(),
        }
    }

    pub fn from_domain(err: &DomainError) -> Self {
        let code = match err {
            DomainError::Validation(_) => "validation",
            DomainError::NotFound(_) => "not_found",
            DomainError::Conflict(_) => "conflict",
            DomainError::Forbidden(_) => "forbidden",
            DomainError::Unavailable(_) => "unavailable",
            DomainError::Internal(_) => "internal",
        };
        Self::error(code, err.to_string())
    }
}

/// What one registry operation changed for the user it touched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PresenceChange {
    /// Effective status or text changed (or the user just came online).
    Changed(PresenceUser),
    /// The user's last connection closed.
    Offline {
        id: String,
        name: String,
    },
    Unchanged,
}

impl PresenceChange {
    /// The message to tell others about this change, if any.
    pub fn into_msg(self) -> Option<ServerPresenceMsg> {
        match self {
            Self::Changed(user) => Some(ServerPresenceMsg::Presence { user }),
            Self::Offline { id, name } => Some(ServerPresenceMsg::Offline { id, name }),
            Self::Unchanged => None,
        }
    }
}

/// Returns the trimmed display name, 1-40 characters (same rule as huddle participants).
pub fn validate_presence_name(name: &str) -> DomainResult<String> {
    validate_participant_name(name)
}

/// Validates a chosen status (`online`, `focus`, `away`) and its description.
pub fn validate_presence_update(
    status: &str,
    text: &str,
    in_huddle: bool,
) -> DomainResult<PresenceUpdate> {
    let status = match status {
        "online" => PresenceStatus::Online,
        "focus" => PresenceStatus::Focus,
        "away" => PresenceStatus::Away,
        other => {
            return Err(DomainError::Validation(format!(
                "status must be online, focus or away, got {other:?}"
            )));
        }
    };
    let text = text.trim();
    if text.chars().count() > MAX_STATUS_TEXT {
        return Err(DomainError::Validation(format!(
            "status text must be at most {MAX_STATUS_TEXT} characters"
        )));
    }
    Ok(PresenceUpdate {
        status,
        text: text.to_string(),
        in_huddle,
    })
}
