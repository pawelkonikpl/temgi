use std::sync::Arc;

use crate::domain::{
    ChatRepo, DomainResult, SprintRepo, TaskContext, TaskDetailsRepo, TaskKey, TaskRepo,
};

#[derive(Clone)]
pub struct ContextService {
    tasks: Arc<dyn TaskRepo>,
    chat: Arc<dyn ChatRepo>,
    details: Arc<dyn TaskDetailsRepo>,
    sprints: Arc<dyn SprintRepo>,
}

impl ContextService {
    pub fn new(
        tasks: Arc<dyn TaskRepo>,
        chat: Arc<dyn ChatRepo>,
        details: Arc<dyn TaskDetailsRepo>,
        sprints: Arc<dyn SprintRepo>,
    ) -> Self {
        Self {
            tasks,
            chat,
            details,
            sprints,
        }
    }

    /// The task plus its sprint, pinned threads, acceptance criteria and comments.
    pub async fn get(&self, task_key: &str) -> DomainResult<TaskContext> {
        let task = self.tasks.get(task_key.parse::<TaskKey>()?).await?;
        let threads = self.chat.pinned_threads(task.id).await?;
        let criteria = self.details.criteria(task.id).await?;
        let comments = self.details.comments(task.id).await?;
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
        })
    }
}
