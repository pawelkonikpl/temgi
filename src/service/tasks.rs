use std::sync::Arc;

use chrono::Utc;

use super::sprints::{assignable_sprint, check_sprint_filter};
use crate::domain::{
    Board, BoardRepo, DomainError, DomainResult, NewTask, SprintRepo, Task, TaskFilter, TaskKey,
    TaskPatch, TaskRepo, validate_new_task, validate_patch,
};

#[derive(Clone)]
pub struct TaskService {
    repo: Arc<dyn TaskRepo>,
    boards: Arc<dyn BoardRepo>,
    sprints: Arc<dyn SprintRepo>,
}

impl TaskService {
    pub fn new(
        repo: Arc<dyn TaskRepo>,
        boards: Arc<dyn BoardRepo>,
        sprints: Arc<dyn SprintRepo>,
    ) -> Self {
        Self {
            repo,
            boards,
            sprints,
        }
    }

    pub async fn create(&self, mut task: NewTask) -> DomainResult<Task> {
        validate_new_task(&task)?;
        if task.board.trim().is_empty() {
            return Err(DomainError::Validation("board is required".into()));
        }
        let board = self.boards.get(task.board.trim()).await?;
        let status = match task.status.take() {
            Some(status) => status,
            None => first_column(&board)?,
        };
        check_status(&board, &status)?;
        let sprint = task.sprint.take().unwrap_or_default();
        task.sprint = assignable_sprint(self.sprints.as_ref(), &board.slug, &sprint)
            .await?
            .map(|id| id.to_string());
        task.board = board.slug;
        task.status = Some(status);
        task.title = task.title.trim().to_string();
        self.repo.create(&task).await
    }

    /// A status filter needs a board, because column keys are per board.
    pub async fn list(&self, filter: TaskFilter) -> DomainResult<Vec<Task>> {
        match (&filter.board, &filter.status) {
            (None, Some(_)) => {
                return Err(DomainError::Validation(
                    "filtering by status requires a board".into(),
                ));
            }
            (Some(slug), status) => {
                let board = self.boards.get(slug).await?;
                if let Some(status) = status {
                    check_status(&board, status)?;
                }
            }
            (None, None) => {}
        }
        if let Some(sprint) = filter.sprint {
            check_sprint_filter(self.sprints.as_ref(), filter.board.as_deref(), sprint).await?;
        }
        self.repo.list(&filter).await
    }

    pub async fn get(&self, key: &str) -> DomainResult<Task> {
        self.repo.get(key.parse::<TaskKey>()?).await
    }

    pub async fn update(&self, key: &str, patch: TaskPatch) -> DomainResult<Task> {
        validate_patch(&patch)?;
        let mut task = self.get(key).await?;
        if let Some(title) = patch.title {
            task.title = title.trim().to_string();
        }
        if let Some(description) = patch.description {
            task.description = description;
        }
        if let Some(status) = patch.status {
            check_status(&self.boards.get(&task.board).await?, &status)?;
            task.status = status;
        }
        if let Some(sprint) = patch.sprint {
            task.sprint = assignable_sprint(self.sprints.as_ref(), &task.board, &sprint).await?;
        }
        if let Some(assignee) = patch.assignee {
            task.assignee = Some(assignee).filter(|a| !a.trim().is_empty());
        }
        task.updated_at = Utc::now();
        self.repo.update(&task).await
    }
}

fn first_column(board: &Board) -> DomainResult<String> {
    board
        .columns
        .first()
        .map(|c| c.key.clone())
        .ok_or_else(|| DomainError::Validation(format!("board '{}' has no columns", board.slug)))
}

/// The status must be a column key of the given board.
fn check_status(board: &Board, status: &str) -> DomainResult<()> {
    if board.column(status).is_some() {
        return Ok(());
    }
    Err(DomainError::Validation(format!(
        "unknown status '{status}' for board '{}', expected one of: {}",
        board.slug,
        board.column_keys().join(", ")
    )))
}
