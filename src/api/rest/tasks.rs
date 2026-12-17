use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;

use super::error::ApiResult;
use crate::domain::{
    CurrentUser, NewTask, Task, TaskContext, TaskFilter, TaskPatch, normalize_label,
    parse_sprint_id,
};
use crate::service::Services;

#[derive(Deserialize)]
pub struct ListQuery {
    board: Option<String>,
    status: Option<String>,
    sprint: Option<String>,
    priority: Option<String>,
    label: Option<String>,
}

pub async fn create(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Json(body): Json<NewTask>,
) -> ApiResult<(StatusCode, Json<Task>)> {
    Ok((
        StatusCode::CREATED,
        Json(s.tasks.create(&user, body).await?),
    ))
}

pub async fn list(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Query(q): Query<ListQuery>,
) -> ApiResult<Json<Vec<Task>>> {
    let filter = TaskFilter {
        board: q.board,
        status: q.status,
        sprint: q.sprint.as_deref().map(parse_sprint_id).transpose()?,
        priority: q.priority.as_deref().map(str::parse).transpose()?,
        label: q.label.as_deref().map(normalize_label).transpose()?,
    };
    Ok(Json(s.tasks.list(&user, filter).await?))
}

pub async fn get(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Path(key): Path<String>,
) -> ApiResult<Json<Task>> {
    Ok(Json(s.tasks.get(&user, &key).await?))
}

pub async fn update(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Path(key): Path<String>,
    Json(patch): Json<TaskPatch>,
) -> ApiResult<Json<Task>> {
    Ok(Json(s.tasks.update(&user, &key, patch).await?))
}

pub async fn context(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Path(key): Path<String>,
) -> ApiResult<Json<TaskContext>> {
    Ok(Json(s.context.get(&user, &key).await?))
}
