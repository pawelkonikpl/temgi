use std::sync::Arc;

use uuid::Uuid;

use super::access::BoardGate;
use crate::domain::{
    CurrentUser, DomainError, DomainResult, NewSprint, Sprint, SprintPatch, SprintRepo,
    SprintState, apply_sprint_patch, parse_sprint_id, validate_new_sprint,
};

#[derive(Clone)]
pub struct SprintService {
    sprints: Arc<dyn SprintRepo>,
    gate: BoardGate,
}

impl SprintService {
    pub fn new(sprints: Arc<dyn SprintRepo>, gate: BoardGate) -> Self {
        Self { sprints, gate }
    }

    pub async fn create(
        &self,
        user: &CurrentUser,
        board: &str,
        sprint: NewSprint,
    ) -> DomainResult<Sprint> {
        let board = self.gate.board(user, board).await?;
        let draft = validate_new_sprint(&sprint)?;
        self.sprints.create(board.id, &draft).await
    }

    pub async fn list(&self, user: &CurrentUser, board: &str) -> DomainResult<Vec<Sprint>> {
        let board = self.gate.board(user, board).await?;
        self.sprints.list(Some(board.id)).await
    }

    /// Sprints of every board, grouped by board.
    pub async fn list_all(&self, user: &CurrentUser) -> DomainResult<Vec<Sprint>> {
        let visible = self.gate.board_slugs(user).await?;
        let mut sprints = self.sprints.list(None).await?;
        sprints.retain(|s| visible.contains(&s.board));
        Ok(sprints)
    }

    pub async fn get(&self, user: &CurrentUser, id: &str) -> DomainResult<Sprint> {
        let sprint = self.sprints.get(parse_sprint_id(id)?).await?;
        self.gate
            .require(user, &sprint.board, || format!("sprint {id}"))
            .await?;
        Ok(sprint)
    }

    pub async fn update(
        &self,
        user: &CurrentUser,
        id: &str,
        patch: SprintPatch,
    ) -> DomainResult<Sprint> {
        let current = self.get(user, id).await?;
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
