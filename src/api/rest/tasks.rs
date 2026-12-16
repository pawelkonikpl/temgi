use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;

use super::error::ApiResult;
use crate::domain::{
    NewTask, Task, TaskContext, TaskFilter, TaskPatch, normalize_label, parse_sprint_id,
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
    Json(body): Json<NewTask>,
) -> ApiResult<(StatusCode, Json<Task>)> {
    Ok((StatusCode::CREATED, Json(s.tasks.create(body).await?)))
}

pub async fn list(
    State(s): State<Services>,
    Query(q): Query<ListQuery>,
) -> ApiResult<Json<Vec<Task>>> {
    let filter = TaskFilter {
        board: q.board,
        status: q.status,
        sprint: q.sprint.as_deref().map(parse_sprint_id).transpose()?,
        priority: q.priority.as_deref().map(str::parse).transpose()?,
        label: q.label.as_deref().map(normalize_label).transpose()?,
    };
    Ok(Json(s.tasks.list(filter).await?))
}

pub async fn get(State(s): State<Services>, Path(key): Path<String>) -> ApiResult<Json<Task>> {
    Ok(Json(s.tasks.get(&key).await?))
}

pub async fn update(
    State(s): State<Services>,
    Path(key): Path<String>,
    Json(patch): Json<TaskPatch>,
) -> ApiResult<Json<Task>> {
    Ok(Json(s.tasks.update(&key, patch).await?))
}

pub async fn context(
    State(s): State<Services>,
    Path(key): Path<String>,
) -> ApiResult<Json<TaskContext>> {
    Ok(Json(s.context.get(&key).await?))
}
