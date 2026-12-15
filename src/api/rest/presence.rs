use axum::{Json, extract::State};

use crate::domain::PresenceUser;
use crate::service::Services;

/// `GET /presence`: users online right now, with their effective status.
pub async fn list(State(s): State<Services>) -> Json<Vec<PresenceUser>> {
    Json(s.presence.list())
}
