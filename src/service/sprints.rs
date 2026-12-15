use std::sync::Arc;

use uuid::Uuid;

use crate::domain::{
    BoardRepo, DomainError, DomainResult, NewSprint, Sprint, SprintPatch, SprintRepo, SprintState,
    apply_sprint_patch, parse_sprint_id, validate_new_sprint,
};

#[derive(Clone)]
pub struct SprintService {
    sprints: Arc<dyn SprintRepo>,
    boards: Arc<dyn BoardRepo>,
}

impl SprintService {
    pub fn new(sprints: Arc<dyn SprintRepo>, boards: Arc<dyn BoardRepo>) -> Self {
        Self { sprints, boards }
    }

    pub async fn create(&self, board: &str, sprint: NewSprint) -> DomainResult<Sprint> {
        let board = self.boards.get(board).await?;
        let draft = validate_new_sprint(&sprint)?;
        self.sprints.create(board.id, &draft).await
    }

    pub async fn list(&self, board: &str) -> DomainResult<Vec<Sprint>> {
        let board = self.boards.get(board).await?;
        self.sprints.list(Some(board.id)).await
    }

    /// Sprints of every board, grouped by board.
    pub async fn list_all(&self) -> DomainResult<Vec<Sprint>> {
        self.sprints.list(None).await
    }

    pub async fn get(&self, id: &str) -> DomainResult<Sprint> {
        self.sprints.get(parse_sprint_id(id)?).await
    }

    pub async fn update(&self, id: &str, patch: SprintPatch) -> DomainResult<Sprint> {
        let current = self.get(id).await?;
        let draft = apply_sprint_patch(&current, &patch)?;
        self.sprints.update(current.id, &draft).await
    }
}

/// Resolves a task's requested sprint: blank means none; otherwise the sprint
/// must exist (404), belong to `board` and not be closed (400).
pub async fn assignable_sprint(
    sprints: &dyn SprintRepo,
    board: &str,
    raw: &str,
) -> DomainResult<Option<Uuid>> {
    if raw.trim().is_empty() {
        return Ok(None);
    }
    let sprint = sprints.get(parse_sprint_id(raw)?).await?;
    if sprint.board != board {
        return Err(DomainError::Validation(format!(
            "sprint '{}' belongs to board '{}', not '{board}'",
            sprint.name, sprint.board
        )));
    }
    if sprint.state == SprintState::Closed {
        return Err(DomainError::Validation(format!(
            "sprint '{}' is closed",
            sprint.name
        )));
    }
    Ok(Some(sprint.id))
}

/// A sprint filter needs its own board, so the two can't disagree.
pub async fn check_sprint_filter(
    sprints: &dyn SprintRepo,
    board: Option<&str>,
    sprint: Uuid,
) -> DomainResult<()> {
    let found = sprints.get(sprint).await?;
    match board {
        Some(board) if board == found.board => Ok(()),
        Some(board) => Err(DomainError::Validation(format!(
            "sprint '{}' does not belong to board '{board}'",
            found.name
        ))),
        None => Err(DomainError::Validation(
            "filtering by sprint requires a board".into(),
        )),
    }
}
