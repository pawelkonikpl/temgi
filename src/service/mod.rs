//! Use cases shared by the REST and MCP layers.

mod boards;
mod calls;
mod chat;
mod context;
mod markdown;
mod tasks;

use std::sync::Arc;

pub use boards::BoardService;
pub use calls::CallService;
pub use chat::ChatService;
pub use context::ContextService;
pub use markdown::{render_boards, render_context};
pub use tasks::TaskService;

use crate::domain::{BoardRepo, CallRooms, ChatRepo, TaskRepo};

/// All services, wired once and cloned cheaply into each API layer.
#[derive(Clone)]
pub struct Services {
    pub boards: BoardService,
    pub tasks: TaskService,
    pub chat: ChatService,
    pub context: ContextService,
    pub calls: CallService,
}

impl Services {
    pub fn new(
        tasks: Arc<dyn TaskRepo>,
        chat: Arc<dyn ChatRepo>,
        boards: Arc<dyn BoardRepo>,
        rooms: Arc<dyn CallRooms>,
        ice_servers: Vec<String>,
    ) -> Self {
        Self {
            calls: CallService::new(chat.clone(), rooms, ice_servers),
            boards: BoardService::new(boards.clone(), chat.clone()),
            tasks: TaskService::new(tasks.clone(), boards),
            chat: ChatService::new(chat.clone(), tasks.clone()),
            context: ContextService::new(tasks, chat),
        }
    }
}
