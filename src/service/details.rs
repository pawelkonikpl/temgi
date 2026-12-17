use std::sync::Arc;

use uuid::Uuid;

use super::access::BoardGate;
use crate::domain::{
    Comment, Criterion, CriterionPatch, CurrentUser, DomainError, DomainResult, MAX_CRITERIA,
    NewComment, TaskDetailsRepo, validate_criterion_patch, validate_criterion_text,
    validate_new_comment,
};

/// Acceptance criteria and comments of a task, addressed by task key.
#[derive(Clone)]
pub struct TaskDetailsService {
    tasks: BoardGate,
    details: Arc<dyn TaskDetailsRepo>,
}

impl TaskDetailsService {
    pub fn new(tasks: BoardGate, details: Arc<dyn TaskDetailsRepo>) -> Self {
        Self { tasks, details }
    }

    async fn task_id(&self, user: &CurrentUser, key: &str) -> DomainResult<Uuid> {
        Ok(self.tasks.task(user, key).await?.id)
    }

    pub async fn criteria(&self, user: &CurrentUser, key: &str) -> DomainResult<Vec<Criterion>> {
        self.details.criteria(self.task_id(user, key).await?).await
    }

    pub async fn add_criterion(
        &self,
        user: &CurrentUser,
        key: &str,
        text: &str,
    ) -> DomainResult<Criterion> {
        validate_criterion_text(text)?;
        let task_id = self.task_id(user, key).await?;
        if self.details.criteria(task_id).await?.len() >= MAX_CRITERIA {
            return Err(DomainError::Validation(format!(
                "a task can have at most {MAX_CRITERIA} acceptance criteria"
            )));
        }
        self.details.add_criterion(task_id, text.trim()).await
    }

    pub async fn update_criterion(
        &self,
        user: &CurrentUser,
        key: &str,
        id: Uuid,
        mut patch: CriterionPatch,
    ) -> DomainResult<Criterion> {
        validate_criterion_patch(&patch)?;
        patch.text = patch.text.map(|t| t.trim().to_string());
        let task_id = self.task_id(user, key).await?;
        self.details.update_criterion(task_id, id, &patch).await
    }

    pub async fn delete_criterion(
        &self,
        user: &CurrentUser,
        key: &str,
        id: Uuid,
    ) -> DomainResult<()> {
        let task_id = self.task_id(user, key).await?;
        self.details.delete_criterion(task_id, id).await
    }

    pub async fn comments(&self, user: &CurrentUser, key: &str) -> DomainResult<Vec<Comment>> {
        self.details.comments(self.task_id(user, key).await?).await
    }

    /// Comments as `author`; whatever author the caller put in `comment` is replaced.
    pub async fn add_comment(
        &self,
        key: &str,
        author: &CurrentUser,
        mut comment: NewComment,
    ) -> DomainResult<Comment> {
        comment.author = author.name.clone();
        comment.author_id = Some(author.id.clone());
        validate_new_comment(&comment)?;
        comment.author = comment.author.trim().to_string();
        comment.body = comment.body.trim().to_string();
        let task_id = self.task_id(author, key).await?;
        self.details.add_comment(task_id, &comment).await
    }
}
