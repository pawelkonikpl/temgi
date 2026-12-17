//! Huddle transcripts over REST: switching transcription, uploading audio chunks of the
//! user's own microphone, reading, retrying the summary and pinning to tasks.

use axum::{
    Extension, Json,
    extract::{DefaultBodyLimit, Multipart, Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use super::error::{ApiError, ApiResult};
use crate::domain::{AudioChunk, CurrentUser, DomainError, MAX_CHUNK_BYTES, Transcript};
use crate::service::Services;

/// Room above the chunk limit, so an oversize chunk gets our 400 instead of a bare 413.
pub fn chunk_body_limit() -> DefaultBodyLimit {
    DefaultBodyLimit::max(MAX_CHUNK_BYTES * 2)
}

#[derive(Deserialize)]
pub struct Switch {
    on: bool,
}

/// `POST /channels/{name}/call/transcript` `{on}`: only huddle participants may switch.
pub async fn switch(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Path(name): Path<String>,
    Json(body): Json<Switch>,
) -> ApiResult<Json<serde_json::Value>> {
    let transcript = s.transcripts.set(&name, &user, body.on).await?;
    Ok(Json(json!({ "on": body.on, "transcript": transcript })))
}

/// `POST /channels/{name}/call/transcript/chunks`, multipart: `audio` (file), `started_at`
/// (RFC 3339) and `duration_ms`. 201 with the segment, or 204 for silence.
pub async fn chunk(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Path(name): Path<String>,
    multipart: Multipart,
) -> ApiResult<Response> {
    let chunk = read_chunk(multipart).await?;
    Ok(match s.transcripts.add_chunk(&name, &user, chunk).await? {
        Some(segment) => (StatusCode::CREATED, Json(segment)).into_response(),
        None => StatusCode::NO_CONTENT.into_response(),
    })
}

fn bad(msg: impl Into<String>) -> ApiError {
    ApiError(DomainError::Validation(msg.into()))
}

async fn read_chunk(mut multipart: Multipart) -> ApiResult<AudioChunk> {
    let (mut audio, mut started_at, mut duration_ms) = (None, None, None);
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| bad(e.body_text()))?
    {
        match field.name().unwrap_or_default() {
            "audio" => {
                let kind = field.content_type().unwrap_or_default().to_string();
                let bytes = field.bytes().await.map_err(|e| bad(e.body_text()))?;
                audio = Some((bytes.to_vec(), kind));
            }
            "started_at" => started_at = Some(field.text().await.map_err(|e| bad(e.body_text()))?),
            "duration_ms" => {
                duration_ms = Some(field.text().await.map_err(|e| bad(e.body_text()))?)
            }
            _ => {}
        }
    }
    let (bytes, content_type) = audio.ok_or_else(|| bad("missing field audio"))?;
    let started_at = started_at
        .and_then(|v| DateTime::parse_from_rfc3339(v.trim()).ok())
        .map(|d| d.with_timezone(&Utc))
        .ok_or_else(|| bad("started_at must be an RFC 3339 time"))?;
    let duration_ms = duration_ms
        .and_then(|v| v.trim().parse().ok())
        .ok_or_else(|| bad("duration_ms must be a whole number"))?;
    Ok(AudioChunk {
        bytes,
        content_type,
        started_at,
        duration_ms,
    })
}

/// `GET /channels/{name}/transcripts`: newest first, without the text.
pub async fn list(
    State(s): State<Services>,
    Path(name): Path<String>,
) -> ApiResult<Json<Vec<Transcript>>> {
    Ok(Json(s.transcripts.list(&name).await?))
}

/// `GET /transcripts/{id}`: with every segment.
pub async fn get(State(s): State<Services>, Path(id): Path<Uuid>) -> ApiResult<Json<Transcript>> {
    Ok(Json(s.transcripts.get(id).await?))
}

/// `POST /transcripts/{id}/summary`: writes the summary again after `summary_failed`.
pub async fn retry_summary(
    State(s): State<Services>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<Transcript>> {
    Ok(Json(s.transcripts.retry_summary(id).await?))
}

#[derive(Deserialize)]
pub struct PinBody {
    transcript_id: Uuid,
}

/// `POST /tasks/{key}/transcripts` `{transcript_id}`: 201 new pin, 200 already pinned.
pub async fn pin(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Path(key): Path<String>,
    Json(body): Json<PinBody>,
) -> ApiResult<StatusCode> {
    let created = s.transcripts.pin(&user, &key, body.transcript_id).await?;
    Ok(if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    })
}
