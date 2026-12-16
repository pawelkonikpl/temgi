use axum::{
    Extension, Json,
    extract::{Path, State},
};
use serde_json::{Value, json};

use super::error::ApiResult;
use crate::domain::{ActiveCall, CurrentUser};
use crate::service::Services;

/// `GET /channels/{name}/call`: who is in the channel's huddle right now.
pub async fn participants(
    State(s): State<Services>,
    Path(name): Path<String>,
) -> ApiResult<Json<Value>> {
    let participants = s.calls.participants(&name).await?;
    Ok(Json(
        json!({ "channel": name, "participants": participants }),
    ))
}

/// `GET /calls`: channels with an active huddle.
pub async fn active(State(s): State<Services>) -> Json<Vec<ActiveCall>> {
    Json(s.calls.active())
}

/// How long each recorded chunk of a participant's microphone lasts.
const CHUNK_SECONDS: u32 = 15;

/// `GET /call-config`: ICE servers in the shape `RTCPeerConnection` expects (with short-lived
/// TURN credentials of the signed-in user when TURN is on), and whether huddles can be
/// transcribed.
pub async fn config(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
) -> Json<Value> {
    Json(json!({
        "ice_servers": s.calls.ice_servers(&user),
        "transcription": { "enabled": s.transcripts.enabled(), "chunk_seconds": CHUNK_SECONDS },
    }))
}
