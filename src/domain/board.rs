use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::BoardAccess;

/// A kanban board whose columns (task statuses) are stored data, not code.
#[derive(Debug, Clone, Serialize)]
pub struct Board {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    /// Name of the chat channel shown next to the board, if any.
    pub channel: Option<String>,
    /// Columns ordered left to right.
    pub columns: Vec<Column>,
    /// Who may open the board; only the admin API shows it.
    #[serde(skip)]
    pub access: BoardAccess,
    pub created_at: DateTime<Utc>,
}

impl Board {
    pub fn column(&self, key: &str) -> Option<&Column> {
        self.columns.iter().find(|c| c.key == key)
    }

    pub fn column_keys(&self) -> Vec<&str> {
        self.columns.iter().map(|c| c.key.as_str()).collect()
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Column {
    pub key: String,
    pub name: String,
    pub position: i32,
}

/// One entry of a column configuration; list order sets the position.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnSpec {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewBoard {
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub name: String,
    pub channel: Option<String>,
    #[serde(default)]
    pub columns: Vec<ColumnSpec>,
    /// Set by the admin API; boards created elsewhere are open to everyone.
    #[serde(skip)]
    pub access: BoardAccess,
}

/// Partial update; `channel: ""` detaches the channel.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct BoardPatch {
    pub name: Option<String>,
    pub channel: Option<String>,
}
