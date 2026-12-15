use std::sync::Arc;

use crate::domain::{
    Board, BoardPatch, BoardRepo, ChatRepo, ColumnSpec, DomainResult, NewBoard,
    validate_board_patch, validate_columns, validate_new_board,
};

#[derive(Clone)]
pub struct BoardService {
    boards: Arc<dyn BoardRepo>,
    chat: Arc<dyn ChatRepo>,
}

impl BoardService {
    pub fn new(boards: Arc<dyn BoardRepo>, chat: Arc<dyn ChatRepo>) -> Self {
        Self { boards, chat }
    }

    pub async fn create(&self, mut board: NewBoard) -> DomainResult<Board> {
        validate_new_board(&board)?;
        board.name = board.name.trim().to_string();
        board.columns = trim_columns(board.columns);
        board.channel = self.resolve_channel(board.channel).await?;
        self.boards.create(&board).await
    }

    pub async fn list(&self) -> DomainResult<Vec<Board>> {
        self.boards.list().await
    }

    pub async fn get(&self, slug: &str) -> DomainResult<Board> {
        self.boards.get(slug).await
    }

    pub async fn update(&self, slug: &str, patch: BoardPatch) -> DomainResult<Board> {
        validate_board_patch(&patch)?;
        let mut board = self.boards.get(slug).await?;
        if let Some(name) = patch.name {
            board.name = name.trim().to_string();
        }
        if patch.channel.is_some() {
            board.channel = self.resolve_channel(patch.channel).await?;
        }
        self.boards.update(&board).await
    }

    /// Replaces the board's column configuration and returns the updated board.
    pub async fn replace_columns(
        &self,
        slug: &str,
        columns: Vec<ColumnSpec>,
    ) -> DomainResult<Board> {
        validate_columns(&columns)?;
        let board = self.boards.get(slug).await?;
        self.boards
            .replace_columns(board.id, &trim_columns(columns))
            .await?;
        self.boards.get(slug).await
    }

    /// Blank means "no channel"; otherwise the channel must exist (404 if not).
    async fn resolve_channel(&self, channel: Option<String>) -> DomainResult<Option<String>> {
        match channel.filter(|c| !c.trim().is_empty()) {
            Some(name) => Ok(Some(self.chat.channel_by_name(name.trim()).await?.name)),
            None => Ok(None),
        }
    }
}

fn trim_columns(columns: Vec<ColumnSpec>) -> Vec<ColumnSpec> {
    columns
        .into_iter()
        .map(|c| ColumnSpec {
            key: c.key,
            name: c.name.trim().to_string(),
        })
        .collect()
}
