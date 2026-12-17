use std::sync::Arc;

use super::access::BoardGate;
use crate::domain::{
    AdminBoard, AdminBoardPatch, Board, BoardAccess, BoardPatch, BoardRepo, ChatRepo, ColumnSpec,
    CurrentUser, DomainError, DomainResult, NewAdminBoard, NewBoard, Visibility, parse_rules,
    validate_board_patch, validate_columns, validate_new_board,
};

#[derive(Clone)]
pub struct BoardService {
    boards: Arc<dyn BoardRepo>,
    chat: Arc<dyn ChatRepo>,
    gate: BoardGate,
}

impl BoardService {
    pub fn new(boards: Arc<dyn BoardRepo>, chat: Arc<dyn ChatRepo>, gate: BoardGate) -> Self {
        Self { boards, chat, gate }
    }

    /// Admins only; the board is open to everyone until its access is changed.
    pub async fn create(&self, user: &CurrentUser, board: NewBoard) -> DomainResult<Board> {
        require_admin(user)?;
        self.insert(board).await
    }

    /// The boards `user` may open.
    pub async fn list(&self, user: &CurrentUser) -> DomainResult<Vec<Board>> {
        self.gate.boards(user).await
    }

    pub async fn get(&self, user: &CurrentUser, slug: &str) -> DomainResult<Board> {
        self.gate.board(user, slug).await
    }

    /// Renaming and moving a board to another channel is for admins only.
    pub async fn update(
        &self,
        user: &CurrentUser,
        slug: &str,
        patch: BoardPatch,
    ) -> DomainResult<Board> {
        require_admin(user)?;
        let board = self.boards.get(slug).await?;
        let board = self.apply_patch(board, patch).await?;
        self.boards.update(&board).await
    }

    /// Replaces the board's column configuration; anyone who may open the board may do it.
    pub async fn replace_columns(
        &self,
        user: &CurrentUser,
        slug: &str,
        columns: Vec<ColumnSpec>,
    ) -> DomainResult<Board> {
        validate_columns(&columns)?;
        let board = self.gate.board(user, slug).await?;
        self.boards
            .replace_columns(board.id, &trim_columns(columns))
            .await?;
        self.boards.get(slug).await
    }

    /// Every board with its access settings (admin panel).
    pub async fn admin_list(&self, user: &CurrentUser) -> DomainResult<Vec<AdminBoard>> {
        require_admin(user)?;
        let boards = self.boards.list().await?;
        Ok(boards.into_iter().map(AdminBoard::from).collect())
    }

    pub async fn admin_create(
        &self,
        user: &CurrentUser,
        input: NewAdminBoard,
    ) -> DomainResult<AdminBoard> {
        require_admin(user)?;
        let mut board = input.board;
        board.access = BoardAccess {
            access: input
                .access
                .as_deref()
                .map(Visibility::parse)
                .transpose()?
                .unwrap_or_default(),
            rules: parse_rules(input.rules)?,
        };
        Ok(self.insert(board).await?.into())
    }

    pub async fn admin_update(
        &self,
        user: &CurrentUser,
        slug: &str,
        patch: AdminBoardPatch,
    ) -> DomainResult<AdminBoard> {
        require_admin(user)?;
        let access = patch.access.as_deref().map(Visibility::parse).transpose()?;
        let rules = patch.rules.map(parse_rules).transpose()?;
        let board = self.boards.get(slug).await?;
        let mut board = self.apply_patch(board, patch.board).await?;
        if let Some(access) = access {
            board.access.access = access;
        }
        if let Some(rules) = rules {
            board.access.rules = rules;
        }
        Ok(self.boards.update(&board).await?.into())
    }

    async fn insert(&self, mut board: NewBoard) -> DomainResult<Board> {
        validate_new_board(&board)?;
        board.name = board.name.trim().to_string();
        board.columns = trim_columns(board.columns);
        board.channel = self.resolve_channel(board.channel).await?;
        self.boards.create(&board).await
    }

    async fn apply_patch(&self, mut board: Board, patch: BoardPatch) -> DomainResult<Board> {
        validate_board_patch(&patch)?;
        if let Some(name) = patch.name {
            board.name = name.trim().to_string();
        }
        if patch.channel.is_some() {
            board.channel = self.resolve_channel(patch.channel).await?;
        }
        Ok(board)
    }

    /// Blank means "no channel"; otherwise the channel must exist (404 if not).
    async fn resolve_channel(&self, channel: Option<String>) -> DomainResult<Option<String>> {
        match channel.filter(|c| !c.trim().is_empty()) {
            Some(name) => Ok(Some(self.chat.channel_by_name(name.trim()).await?.name)),
            None => Ok(None),
        }
    }
}

/// `Forbidden` unless the user has the admin role.
pub fn require_admin(user: &CurrentUser) -> DomainResult<()> {
    if user.is_admin {
        Ok(())
    } else {
        Err(DomainError::Forbidden(
            "only admins may manage boards".into(),
        ))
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
