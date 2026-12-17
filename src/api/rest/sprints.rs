use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};

use super::error::ApiResult;
use crate::domain::{CurrentUser, NewSprint, Sprint, SprintPatch};
use crate::service::Services;

pub async fn create(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Path(slug): Path<String>,
    Json(body): Json<NewSprint>,
) -> ApiResult<(StatusCode, Json<Sprint>)> {
    Ok((
        StatusCode::CREATED,
        Json(s.sprints.create(&user, &slug, body).await?),
    ))
}

pub async fn list(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Path(slug): Path<String>,
) -> ApiResult<Json<Vec<Sprint>>> {
    Ok(Json(s.sprints.list(&user, &slug).await?))
}

pub async fn list_all(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
) -> ApiResult<Json<Vec<Sprint>>> {
    Ok(Json(s.sprints.list_all(&user).await?))
}

pub async fn get(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<String>,
) -> ApiResult<Json<Sprint>> {
    Ok(Json(s.sprints.get(&user, &id).await?))
}

pub async fn update(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Path(id): Path<String>,
    Json(patch): Json<SprintPatch>,
) -> ApiResult<Json<Sprint>> {
    Ok(Json(s.sprints.update(&user, &id, patch).await?))
}
