use std::sync::Arc;

use super::access::BoardGate;
use crate::domain::{
    ChatRepo, CurrentUser, DomainResult, SprintRepo, TaskContext, TaskDetailsRepo, TranscriptRepo,
};

#[derive(Clone)]
pub struct ContextService {
    tasks: BoardGate,
    chat: Arc<dyn ChatRepo>,
    details: Arc<dyn TaskDetailsRepo>,
    sprints: Arc<dyn SprintRepo>,
    transcripts: Arc<dyn TranscriptRepo>,
}

impl ContextService {
    pub fn new(
        tasks: BoardGate,
        chat: Arc<dyn ChatRepo>,
        details: Arc<dyn TaskDetailsRepo>,
        sprints: Arc<dyn SprintRepo>,
        transcripts: Arc<dyn TranscriptRepo>,
    ) -> Self {
        Self {
            tasks,
            chat,
            details,
            sprints,
            transcripts,
        }
    }

    /// The task plus its sprint, pinned threads and transcripts, acceptance criteria and comments.
    pub async fn get(&self, user: &CurrentUser, task_key: &str) -> DomainResult<TaskContext> {
        let task = self.tasks.task(user, task_key).await?;
        let threads = self.chat.pinned_threads(task.id).await?;
        let criteria = self.details.criteria(task.id).await?;
        let comments = self.details.comments(task.id).await?;
        let transcripts = self.transcripts.pinned(task.id).await?;
        let sprint = match task.sprint {
            Some(id) => Some(self.sprints.get(id).await?),
            None => None,
        };
        Ok(TaskContext {
            task,
            sprint,
            threads,
            criteria,
            comments,
            transcripts,
        })
    }
}
