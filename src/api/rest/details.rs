use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::error::ApiResult;
use crate::domain::{Comment, Criterion, CriterionPatch, CurrentUser, NewComment, NewCriterion};
use crate::service::Services;

pub async fn list_criteria(
    State(s): State<Services>,
    Path(key): Path<String>,
) -> ApiResult<Json<Vec<Criterion>>> {
    Ok(Json(s.details.criteria(&key).await?))
}

pub async fn add_criterion(
    State(s): State<Services>,
    Path(key): Path<String>,
    Json(body): Json<NewCriterion>,
) -> ApiResult<(StatusCode, Json<Criterion>)> {
    let created = s.details.add_criterion(&key, &body.text).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

pub async fn update_criterion(
    State(s): State<Services>,
    Path((key, id)): Path<(String, Uuid)>,
    Json(patch): Json<CriterionPatch>,
) -> ApiResult<Json<Criterion>> {
    Ok(Json(s.details.update_criterion(&key, id, patch).await?))
}

pub async fn delete_criterion(
    State(s): State<Services>,
    Path((key, id)): Path<(String, Uuid)>,
) -> ApiResult<StatusCode> {
    s.details.delete_criterion(&key, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_comments(
    State(s): State<Services>,
    Path(key): Path<String>,
) -> ApiResult<Json<Vec<Comment>>> {
    Ok(Json(s.details.comments(&key).await?))
}

pub async fn add_comment(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Path(key): Path<String>,
    Json(body): Json<NewComment>,
) -> ApiResult<(StatusCode, Json<Comment>)> {
    let created = s.details.add_comment(&key, &user, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
