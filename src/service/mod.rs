//! Use cases shared by the REST and MCP layers.

mod auth;
mod auth_crypto;
#[cfg(test)]
mod auth_tests;
mod boards;
mod calls;
mod chat;
mod context;
mod details;
mod markdown;
mod presence;
mod sprints;
mod tasks;

use std::sync::Arc;

pub use auth::{AuthService, CallbackParams, LoginResult, SessionPolicy};
pub use auth_crypto::sanitize_return_to;
pub use boards::BoardService;
pub use calls::CallService;
pub use chat::ChatService;
pub use context::ContextService;
pub use details::TaskDetailsService;
pub use markdown::{render_boards, render_context, render_sprints, render_task_list};
pub use presence::PresenceService;
pub use sprints::SprintService;
pub use tasks::TaskService;

use crate::domain::{
    BoardRepo, CallRooms, ChatRepo, PresenceRegistry, SprintRepo, TaskDetailsRepo, TaskRepo,
};

/// In-memory state that lives only while the process runs.
pub struct LiveRegistries {
    pub rooms: Arc<dyn CallRooms>,
    pub presence: Arc<dyn PresenceRegistry>,
}

/// All services, wired once and cloned cheaply into each API layer.
#[derive(Clone)]
pub struct Services {
    pub boards: BoardService,
    pub tasks: TaskService,
    pub chat: ChatService,
    pub context: ContextService,
    pub details: TaskDetailsService,
    pub sprints: SprintService,
    pub calls: CallService,
    pub presence: PresenceService,
}

impl Services {
    pub fn new(
        tasks: Arc<dyn TaskRepo>,
        chat: Arc<dyn ChatRepo>,
        boards: Arc<dyn BoardRepo>,
        details: Arc<dyn TaskDetailsRepo>,
        sprints: Arc<dyn SprintRepo>,
        live: LiveRegistries,
        ice_servers: Vec<String>,
    ) -> Self {
        Self {
            presence: PresenceService::new(live.presence),
            calls: CallService::new(chat.clone(), live.rooms, ice_servers),
            boards: BoardService::new(boards.clone(), chat.clone()),
            sprints: SprintService::new(sprints.clone(), boards.clone()),
            tasks: TaskService::new(tasks.clone(), boards, sprints.clone()),
            chat: ChatService::new(chat.clone(), tasks.clone()),
            details: TaskDetailsService::new(tasks.clone(), details.clone()),
            context: ContextService::new(tasks, chat, details, sprints),
        }
    }
}
