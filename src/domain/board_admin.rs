//! What the admin panel reads and sends: a board together with its access settings.

use serde::{Deserialize, Serialize};

use super::{AccessRule, AccessRuleSpec, Board, BoardPatch, NewBoard, Visibility};

/// A board as the admin panel sees it.
#[derive(Debug, Clone, Serialize)]
pub struct AdminBoard {
    #[serde(flatten)]
    pub board: Board,
    pub access: Visibility,
    pub rules: Vec<AccessRule>,
}

impl From<Board> for AdminBoard {
    fn from(board: Board) -> Self {
        Self {
            access: board.access.access,
            rules: board.access.rules.clone(),
            board,
        }
    }
}

/// `POST /admin/boards`: a new board plus who may open it (default: everyone).
#[derive(Debug, Clone, Deserialize)]
pub struct NewAdminBoard {
    #[serde(flatten)]
    pub board: NewBoard,
    pub access: Option<String>,
    #[serde(default)]
    pub rules: Vec<AccessRuleSpec>,
}

/// `PATCH /admin/boards/{slug}`: fields left out stay; `rules` replaces the whole list.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct AdminBoardPatch {
    #[serde(flatten)]
    pub board: BoardPatch,
    pub access: Option<String>,
    pub rules: Option<Vec<AccessRuleSpec>>,
}
