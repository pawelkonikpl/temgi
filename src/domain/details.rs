//! Acceptance criteria and comments of a task, and their storage contract.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::DomainResult;

/// One checklist item; list order is the order of creation.
#[derive(Debug, Clone, Serialize)]
pub struct Criterion {
    pub id: Uuid,
    pub text: String,
    pub done: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewCriterion {
    #[serde(default)]
    pub text: String,
}

/// Partial update; `None` leaves the field unchanged.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct CriterionPatch {
    pub text: Option<String>,
    pub done: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Comment {
    pub id: Uuid,
    pub author: String,
    /// Keycloak `sub` of the author; `None` for comments written before login existed.
    pub author_id: Option<String>,
    pub body: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewComment {
    /// Set by the service from the signed-in user; never read from the request body.
    #[serde(skip_deserializing)]
    pub author: String,
    #[serde(skip_deserializing)]
    pub author_id: Option<String>,
    #[serde(default)]
    pub body: String,
}

/// Storage contract for criteria and comments. Inputs are validated by the service layer;
/// `task_id` always names an existing task.
#[async_trait]
pub trait TaskDetailsRepo: Send + Sync {
    /// Criteria of the task in creation order.
    async fn criteria(&self, task_id: Uuid) -> DomainResult<Vec<Criterion>>;
    async fn add_criterion(&self, task_id: Uuid, text: &str) -> DomainResult<Criterion>;
    /// Returns `NotFound` when the criterion does not exist or belongs to another task.
    async fn update_criterion(
        &self,
        task_id: Uuid,
        id: Uuid,
        patch: &CriterionPatch,
    ) -> DomainResult<Criterion>;
    /// Returns `NotFound` when the criterion does not exist or belongs to another task.
    async fn delete_criterion(&self, task_id: Uuid, id: Uuid) -> DomainResult<()>;
    /// Comments of the task in chronological order.
    async fn comments(&self, task_id: Uuid) -> DomainResult<Vec<Comment>>;
    async fn add_comment(&self, task_id: Uuid, comment: &NewComment) -> DomainResult<Comment>;
}
