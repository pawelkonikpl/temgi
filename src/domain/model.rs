use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{DomainError, Priority, nullable};

const TASK_KEY_PREFIX: &str = "TEM-";

/// Human-readable task identifier, `TEM-<n>` with n >= 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskKey(pub i64);

impl fmt::Display for TaskKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{TASK_KEY_PREFIX}{}", self.0)
    }
}

impl FromStr for TaskKey {
    type Err = DomainError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.strip_prefix(TASK_KEY_PREFIX)
            .and_then(|n| n.parse::<i64>().ok())
            .filter(|n| *n >= 1)
            .map(TaskKey)
            .ok_or_else(|| DomainError::NotFound(format!("task {s}")))
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Task {
    pub id: Uuid,
    pub key: String,
    pub title: String,
    pub description: String,
    /// Slug of the board the task belongs to.
    pub board: String,
    /// Key of the board column the task sits in.
    pub status: String,
    /// Display name of that column.
    pub status_name: String,
    pub assignee: Option<String>,
    /// Id of the sprint (of the same board) the task is in, if any.
    pub sprint: Option<Uuid>,
    pub priority: Priority,
    /// Normalized labels (`normalize_labels`), in first-occurrence order.
    pub labels: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewTask {
    /// Board slug; required.
    #[serde(default)]
    pub board: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub assignee: Option<String>,
    /// Column key; the board's first column when omitted.
    pub status: Option<String>,
    /// Sprint id (string so a malformed id gives 400); blank or omitted means none.
    pub sprint: Option<String>,
    /// `low|medium|high|urgent`; omitted means `medium`, `null` is rejected. The service
    /// replaces it with the canonical value before the repository sees it.
    #[serde(default, deserialize_with = "nullable")]
    pub priority: Option<Option<String>>,
    /// Omitted means none; the service replaces it with the normalized list.
    #[serde(default, deserialize_with = "nullable")]
    pub labels: Option<Option<Vec<String>>>,
}

/// Filter for listing tasks; a status is only meaningful within a board.
#[derive(Debug, Clone, Default)]
pub struct TaskFilter {
    pub board: Option<String>,
    pub status: Option<String>,
    /// Only tasks of this sprint; requires `board`.
    pub sprint: Option<Uuid>,
    pub priority: Option<Priority>,
    /// Only tasks carrying this (normalized) label.
    pub label: Option<String>,
}

/// Partial update; `None` leaves the field unchanged.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TaskPatch {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    pub assignee: Option<String>,
    /// Sprint id; `""` takes the task out of its sprint.
    pub sprint: Option<String>,
    /// `null` is rejected; omitted leaves it unchanged.
    #[serde(default, deserialize_with = "nullable")]
    pub priority: Option<Option<String>>,
    /// Replaces the whole list; `[]` clears it, `null` is rejected.
    #[serde(default, deserialize_with = "nullable")]
    pub labels: Option<Option<Vec<String>>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Channel {
    pub id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Message {
    pub id: Uuid,
    pub channel_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub author: String,
    /// Keycloak `sub` of the author; `None` for messages written before login existed.
    pub author_id: Option<String>,
    pub body: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewMessage {
    /// Set by the service from the signed-in user; never read from the request body.
    #[serde(skip_deserializing)]
    pub author: String,
    #[serde(skip_deserializing)]
    pub author_id: Option<String>,
    #[serde(default)]
    pub body: String,
    pub parent_id: Option<Uuid>,
}

/// A root message with its replies in chronological order.
#[derive(Debug, Clone, Serialize)]
pub struct Thread {
    pub channel: String,
    pub pinned_at: DateTime<Utc>,
    pub root: Message,
    pub replies: Vec<Message>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TaskContext {
    pub task: Task,
    /// The sprint the task is in, if any.
    pub sprint: Option<super::Sprint>,
    pub threads: Vec<Thread>,
    pub criteria: Vec<super::Criterion>,
    pub comments: Vec<super::Comment>,
    /// Huddle transcripts pinned to the task, with their text.
    pub transcripts: Vec<super::Transcript>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinOutcome {
    Created,
    AlreadyPinned,
}
