//! Use cases shared by the REST and MCP layers.

mod boards;
mod chat;
mod context;
mod markdown;
mod tasks;

use std::sync::Arc;

pub use boards::BoardService;
pub use chat::ChatService;
pub use context::ContextService;
pub use markdown::{render_boards, render_context};
pub use tasks::TaskService;

use crate::domain::{BoardRepo, ChatRepo, TaskRepo};

/// All services, wired once and cloned cheaply into each API layer.
#[derive(Clone)]
pub struct Services {
    pub boards: BoardService,
    pub tasks: TaskService,
    pub chat: ChatService,
    pub context: ContextService,
}

impl Services {
    pub fn new(
        tasks: Arc<dyn TaskRepo>,
        chat: Arc<dyn ChatRepo>,
        boards: Arc<dyn BoardRepo>,
    ) -> Self {
        Self {
            boards: BoardService::new(boards.clone(), chat.clone()),
            tasks: TaskService::new(tasks.clone(), boards),
            chat: ChatService::new(chat.clone(), tasks.clone()),
            context: ContextService::new(tasks, chat),
        }
    }
}
