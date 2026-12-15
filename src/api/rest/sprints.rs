use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use super::error::ApiResult;
use crate::domain::{NewSprint, Sprint, SprintPatch};
use crate::service::Services;

pub async fn create(
    State(s): State<Services>,
    Path(slug): Path<String>,
    Json(body): Json<NewSprint>,
) -> ApiResult<(StatusCode, Json<Sprint>)> {
    Ok((
        StatusCode::CREATED,
        Json(s.sprints.create(&slug, body).await?),
    ))
}

pub async fn list(
    State(s): State<Services>,
    Path(slug): Path<String>,
) -> ApiResult<Json<Vec<Sprint>>> {
    Ok(Json(s.sprints.list(&slug).await?))
}

pub async fn list_all(State(s): State<Services>) -> ApiResult<Json<Vec<Sprint>>> {
    Ok(Json(s.sprints.list_all().await?))
}

pub async fn get(State(s): State<Services>, Path(id): Path<String>) -> ApiResult<Json<Sprint>> {
    Ok(Json(s.sprints.get(&id).await?))
}

pub async fn update(
    State(s): State<Services>,
    Path(id): Path<String>,
    Json(patch): Json<SprintPatch>,
) -> ApiResult<Json<Sprint>> {
    Ok(Json(s.sprints.update(&id, patch).await?))
}
