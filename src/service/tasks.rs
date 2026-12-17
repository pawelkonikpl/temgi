use std::sync::Arc;

use chrono::Utc;

use super::access::BoardGate;
use super::sprints::{assignable_sprint, check_sprint_filter};
use crate::domain::{
    Board, CurrentUser, DomainError, DomainResult, NewTask, Priority, SprintRepo, Task, TaskFilter,
    TaskPatch, TaskRepo, normalize_labels, not_null, validate_new_task, validate_patch,
};

#[derive(Clone)]
pub struct TaskService {
    repo: Arc<dyn TaskRepo>,
    gate: BoardGate,
    sprints: Arc<dyn SprintRepo>,
}

impl TaskService {
    pub fn new(repo: Arc<dyn TaskRepo>, gate: BoardGate, sprints: Arc<dyn SprintRepo>) -> Self {
        Self {
            repo,
            gate,
            sprints,
        }
    }

    pub async fn create(&self, user: &CurrentUser, mut task: NewTask) -> DomainResult<Task> {
        validate_new_task(&task)?;
        let (priority, labels) = new_task_fields(&mut task)?;
        if task.board.trim().is_empty() {
            return Err(DomainError::Validation("board is required".into()));
        }
        let board = self.gate.board(user, task.board.trim()).await?;
        let status = match task.status.take() {
            Some(status) => status,
            None => first_column(&board)?,
        };
        check_status(&board, &status)?;
        let sprint = task.sprint.take().unwrap_or_default();
        task.sprint = assignable_sprint(self.sprints.as_ref(), &board.slug, &sprint)
            .await?
            .map(|id| id.to_string());
        task.priority = Some(Some(priority.as_str().to_string()));
        task.labels = Some(Some(labels));
        task.board = board.slug;
        task.status = Some(status);
        task.title = task.title.trim().to_string();
        self.repo.create(&task).await
    }

    /// A status filter needs a board, because column keys are per board.
    pub async fn list(&self, user: &CurrentUser, filter: TaskFilter) -> DomainResult<Vec<Task>> {
        match (&filter.board, &filter.status) {
            (None, Some(_)) => {
                return Err(DomainError::Validation(
                    "filtering by status requires a board".into(),
                ));
            }
            (Some(slug), status) => {
                let board = self.gate.board(user, slug).await?;
                if let Some(status) = status {
                    check_status(&board, status)?;
                }
            }
            (None, None) => {}
        }
        if let Some(sprint) = filter.sprint {
            check_sprint_filter(self.sprints.as_ref(), filter.board.as_deref(), sprint).await?;
        }
        let mut tasks = self.repo.list(&filter).await?;
        if filter.board.is_none() && !user.is_admin {
            let visible = self.gate.board_slugs(user).await?;
            tasks.retain(|t| visible.contains(&t.board));
        }
        Ok(tasks)
    }

    pub async fn get(&self, user: &CurrentUser, key: &str) -> DomainResult<Task> {
        self.gate.task(user, key).await
    }

    pub async fn update(
        &self,
        user: &CurrentUser,
        key: &str,
        patch: TaskPatch,
    ) -> DomainResult<Task> {
        validate_patch(&patch)?;
        let priority = parse_priority(not_null("priority", patch.priority)?)?;
        let labels = not_null("labels", patch.labels)?
            .map(|raw| normalize_labels(&raw))
            .transpose()?;
        let mut task = self.get(user, key).await?;
        if let Some(priority) = priority {
            task.priority = priority;
        }
        if let Some(labels) = labels {
            task.labels = labels;
        }
        if let Some(title) = patch.title {
            task.title = title.trim().to_string();
        }
        if let Some(description) = patch.description {
            task.description = description;
        }
        if let Some(status) = patch.status {
            check_status(&self.gate.board(user, &task.board).await?, &status)?;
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

/// Validates the new task's priority and labels (before any lookup, so bad input is a 400).
fn new_task_fields(task: &mut NewTask) -> DomainResult<(Priority, Vec<String>)> {
    let priority = parse_priority(not_null("priority", task.priority.take())?)?.unwrap_or_default();
    let labels = match not_null("labels", task.labels.take())? {
        Some(raw) => normalize_labels(&raw)?,
        None => Vec::new(),
    };
    Ok((priority, labels))
}

fn parse_priority(raw: Option<String>) -> DomainResult<Option<Priority>> {
    raw.map(|p| p.parse()).transpose()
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
