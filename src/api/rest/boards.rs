use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};

use super::error::ApiResult;
use crate::domain::{Board, BoardPatch, ColumnSpec, CurrentUser, NewBoard};
use crate::service::Services;

pub async fn create(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Json(body): Json<NewBoard>,
) -> ApiResult<(StatusCode, Json<Board>)> {
    Ok((
        StatusCode::CREATED,
        Json(s.boards.create(&user, body).await?),
    ))
}

pub async fn list(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
) -> ApiResult<Json<Vec<Board>>> {
    Ok(Json(s.boards.list(&user).await?))
}

pub async fn get(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Path(slug): Path<String>,
) -> ApiResult<Json<Board>> {
    Ok(Json(s.boards.get(&user, &slug).await?))
}

pub async fn update(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Path(slug): Path<String>,
    Json(patch): Json<BoardPatch>,
) -> ApiResult<Json<Board>> {
    Ok(Json(s.boards.update(&user, &slug, patch).await?))
}

pub async fn replace_columns(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Path(slug): Path<String>,
    Json(columns): Json<Vec<ColumnSpec>>,
) -> ApiResult<Json<Board>> {
    Ok(Json(s.boards.replace_columns(&user, &slug, columns).await?))
}
