use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::error::ApiResult;
use crate::domain::{Channel, CurrentUser, Message, NewMessage, PinOutcome};
use crate::service::Services;

#[derive(Deserialize)]
pub struct NewChannel {
    name: String,
}

#[derive(Deserialize)]
pub struct NewPin {
    message_id: Uuid,
}

pub async fn create_channel(
    State(s): State<Services>,
    Json(body): Json<NewChannel>,
) -> ApiResult<(StatusCode, Json<Channel>)> {
    Ok((
        StatusCode::CREATED,
        Json(s.chat.create_channel(&body.name).await?),
    ))
}

pub async fn list_channels(State(s): State<Services>) -> ApiResult<Json<Vec<Channel>>> {
    Ok(Json(s.chat.list_channels().await?))
}

pub async fn post_message(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Path(name): Path<String>,
    Json(body): Json<NewMessage>,
) -> ApiResult<(StatusCode, Json<Message>)> {
    Ok((
        StatusCode::CREATED,
        Json(s.chat.post(&name, &user, body).await?),
    ))
}

pub async fn list_messages(
    State(s): State<Services>,
    Path(name): Path<String>,
) -> ApiResult<Json<Vec<Message>>> {
    Ok(Json(s.chat.list_messages(&name).await?))
}

pub async fn pin(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Path(key): Path<String>,
    Json(body): Json<NewPin>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    let status = match s.chat.pin(&user, &key, body.message_id).await? {
        PinOutcome::Created => StatusCode::CREATED,
        PinOutcome::AlreadyPinned => StatusCode::OK,
    };
    Ok((
        status,
        Json(json!({ "task_key": key, "message_id": body.message_id })),
    ))
}
