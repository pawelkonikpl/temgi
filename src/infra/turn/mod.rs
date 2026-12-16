//! Embedded TURN server and its short-lived credentials (`.github/task/turn.md`).

mod auth;
mod credentials;
mod peer_filter;
mod server;

pub use auth::{Refused, check_username};
pub use credentials::{ConfiguredIce, TurnIssuer, TurnSecret};
pub use peer_filter::{PeerPolicy, is_internal};
pub use server::{TurnServer, TurnServerSettings};
