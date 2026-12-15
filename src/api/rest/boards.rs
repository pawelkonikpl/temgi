use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use super::error::ApiResult;
use crate::domain::{Board, BoardPatch, ColumnSpec, NewBoard};
use crate::service::Services;

pub async fn create(
    State(s): State<Services>,
    Json(body): Json<NewBoard>,
) -> ApiResult<(StatusCode, Json<Board>)> {
    Ok((StatusCode::CREATED, Json(s.boards.create(body).await?)))
}

pub async fn list(State(s): State<Services>) -> ApiResult<Json<Vec<Board>>> {
    Ok(Json(s.boards.list().await?))
}

pub async fn get(State(s): State<Services>, Path(slug): Path<String>) -> ApiResult<Json<Board>> {
    Ok(Json(s.boards.get(&slug).await?))
}

pub async fn update(
    State(s): State<Services>,
    Path(slug): Path<String>,
    Json(patch): Json<BoardPatch>,
) -> ApiResult<Json<Board>> {
    Ok(Json(s.boards.update(&slug, patch).await?))
}

pub async fn replace_columns(
    State(s): State<Services>,
    Path(slug): Path<String>,
    Json(columns): Json<Vec<ColumnSpec>>,
) -> ApiResult<Json<Board>> {
    Ok(Json(s.boards.replace_columns(&slug, columns).await?))
}
