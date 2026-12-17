//! The admin panel's API: boards with their access settings, and the Keycloak directory
//! search for the rule picker. Every route answers 403 to non-admins.

use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;

use super::error::ApiResult;
use crate::domain::{
    AdminBoard, AdminBoardPatch, CurrentUser, DirectoryGroup, DirectoryUser, NewAdminBoard,
};
use crate::service::Services;

#[derive(Deserialize)]
pub struct SearchQuery {
    #[serde(default)]
    q: String,
}

pub async fn list_boards(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
) -> ApiResult<Json<Vec<AdminBoard>>> {
    Ok(Json(s.boards.admin_list(&user).await?))
}

pub async fn create_board(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Json(body): Json<NewAdminBoard>,
) -> ApiResult<(StatusCode, Json<AdminBoard>)> {
    let created = s.boards.admin_create(&user, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

pub async fn update_board(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Path(slug): Path<String>,
    Json(patch): Json<AdminBoardPatch>,
) -> ApiResult<Json<AdminBoard>> {
    Ok(Json(s.boards.admin_update(&user, &slug, patch).await?))
}

pub async fn groups(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Query(q): Query<SearchQuery>,
) -> ApiResult<Json<Vec<DirectoryGroup>>> {
    Ok(Json(s.directory.groups(&user, &q.q).await?))
}

pub async fn users(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Query(q): Query<SearchQuery>,
) -> ApiResult<Json<Vec<DirectoryUser>>> {
    Ok(Json(s.directory.users(&user, &q.q).await?))
}
