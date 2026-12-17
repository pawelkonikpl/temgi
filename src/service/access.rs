//! The one place that decides whether the caller may see a board and what hangs off it
//! (tasks, sprints, details, pins). A board the caller may not open looks exactly like a board
//! that does not exist: `NotFound`, so its existence does not leak.

use std::collections::HashSet;
use std::sync::Arc;

use crate::domain::{
    Board, BoardRepo, CurrentUser, DomainError, DomainResult, Task, TaskKey, TaskRepo,
};

#[derive(Clone)]
pub struct BoardGate {
    boards: Arc<dyn BoardRepo>,
    tasks: Arc<dyn TaskRepo>,
}

impl BoardGate {
    pub fn new(boards: Arc<dyn BoardRepo>, tasks: Arc<dyn TaskRepo>) -> Self {
        Self { boards, tasks }
    }

    /// The board, when `user` may open it; `NotFound` otherwise.
    pub async fn board(&self, user: &CurrentUser, slug: &str) -> DomainResult<Board> {
        let board = self.boards.get(slug).await?;
        if board.access.allows(user) {
            Ok(board)
        } else {
            Err(DomainError::NotFound(format!("board {slug}")))
        }
    }

    /// Every board `user` may open, in the repository's order.
    pub async fn boards(&self, user: &CurrentUser) -> DomainResult<Vec<Board>> {
        let mut boards = self.boards.list().await?;
        boards.retain(|b| b.access.allows(user));
        Ok(boards)
    }

    /// Slugs of the boards `user` may open.
    pub async fn board_slugs(&self, user: &CurrentUser) -> DomainResult<HashSet<String>> {
        Ok(self
            .boards(user)
            .await?
            .into_iter()
            .map(|b| b.slug)
            .collect())
    }

    /// The task, when `user` may open its board; `NotFound` ("task KEY") otherwise.
    pub async fn task(&self, user: &CurrentUser, key: &str) -> DomainResult<Task> {
        let task = self.tasks.get(key.parse::<TaskKey>()?).await?;
        self.require(user, &task.board, || format!("task {key}"))
            .await?;
        Ok(task)
    }

    /// `NotFound(what())` unless `user` may open the board with this slug.
    pub async fn require(
        &self,
        user: &CurrentUser,
        slug: &str,
        what: impl FnOnce() -> String,
    ) -> DomainResult<()> {
        if user.is_admin {
            return Ok(());
        }
        match self.board(user, slug).await {
            Ok(_) => Ok(()),
            Err(DomainError::NotFound(_)) => Err(DomainError::NotFound(what())),
            Err(other) => Err(other),
        }
    }
}
