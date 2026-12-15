use std::sync::Arc;

use crate::domain::{ChatRepo, DomainResult, TaskContext, TaskKey, TaskRepo};

#[derive(Clone)]
pub struct ContextService {
    tasks: Arc<dyn TaskRepo>,
    chat: Arc<dyn ChatRepo>,
}

impl ContextService {
    pub fn new(tasks: Arc<dyn TaskRepo>, chat: Arc<dyn ChatRepo>) -> Self {
        Self { tasks, chat }
    }

    /// The task plus every thread pinned to it.
    pub async fn get(&self, task_key: &str) -> DomainResult<TaskContext> {
        let task = self.tasks.get(task_key.parse::<TaskKey>()?).await?;
        let threads = self.chat.pinned_threads(task.id).await?;
        Ok(TaskContext { task, threads })
    }
}
