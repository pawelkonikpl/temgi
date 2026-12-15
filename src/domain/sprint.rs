//! Sprints of a board and their storage contract.

use std::fmt;
use std::str::FromStr;

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{DomainError, DomainResult};

/// Lifecycle of a sprint. A board has at most one `Active` sprint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SprintState {
    Planned,
    Active,
    Closed,
}

impl SprintState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::Active => "active",
            Self::Closed => "closed",
        }
    }
}

impl fmt::Display for SprintState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for SprintState {
    type Err = DomainError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "planned" => Ok(Self::Planned),
            "active" => Ok(Self::Active),
            "closed" => Ok(Self::Closed),
            _ => Err(DomainError::Validation(format!(
                "unknown sprint state '{s}', expected one of: planned, active, closed"
            ))),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Sprint {
    pub id: Uuid,
    /// Slug of the board the sprint belongs to.
    pub board: String,
    pub name: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub state: SprintState,
    /// Tasks assigned to the sprint.
    pub task_count: i64,
    /// Of those, tasks in the last column (highest position) of the board.
    pub completed_count: i64,
    pub created_at: DateTime<Utc>,
}

/// Raw input; dates (`YYYY-MM-DD`) and state are parsed by validation so bad values give 400.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct NewSprint {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub start_date: String,
    #[serde(default)]
    pub end_date: String,
    pub state: Option<String>,
}

/// Partial update; `None` leaves the field unchanged.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SprintPatch {
    pub name: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub state: Option<String>,
}

/// A validated sprint ready to be stored.
#[derive(Debug, Clone)]
pub struct SprintDraft {
    pub name: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub state: SprintState,
}

/// Storage contract for sprints. Inputs are already validated by the service layer.
#[async_trait]
pub trait SprintRepo: Send + Sync {
    async fn create(&self, board_id: Uuid, sprint: &SprintDraft) -> DomainResult<Sprint>;
    /// Sprints of one board, or of every board when `None` (grouped by board in board
    /// creation order). Within a board: active first, then planned by start date
    /// ascending, then closed by end date descending.
    async fn list(&self, board_id: Option<Uuid>) -> DomainResult<Vec<Sprint>>;
    /// Returns `NotFound` when no sprint has this id.
    async fn get(&self, id: Uuid) -> DomainResult<Sprint>;
    /// Persists name, dates and state. Returns `Conflict` and changes nothing
    /// when the board would get a second active sprint.
    async fn update(&self, id: Uuid, sprint: &SprintDraft) -> DomainResult<Sprint>;
}
