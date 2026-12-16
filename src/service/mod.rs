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
mod markdown_transcripts;
mod presence;
mod sprints;
mod tasks;
mod transcript_notes;
mod transcripts;

use std::sync::Arc;

pub use auth::{AuthService, CallbackParams, LoginResult, SessionPolicy};
pub use auth_crypto::sanitize_return_to;
pub use boards::BoardService;
pub use calls::CallService;
pub use chat::ChatService;
pub use context::ContextService;
pub use details::TaskDetailsService;
pub use markdown::{render_boards, render_context, render_sprints, render_task_list};
pub use markdown_transcripts::{render_transcript, render_transcript_list};
pub use presence::PresenceService;
pub use sprints::SprintService;
pub use tasks::TaskService;
pub use transcripts::{SpeechEngines, TranscriptService};

use crate::domain::{
    BoardRepo, CallRooms, ChatRepo, IceCredentials, PresenceRegistry, SprintRepo, TaskDetailsRepo,
    TaskRepo, TranscriptRepo,
};

/// Repositories every service is built from.
pub struct Repos {
    pub tasks: Arc<dyn TaskRepo>,
    pub chat: Arc<dyn ChatRepo>,
    pub boards: Arc<dyn BoardRepo>,
    pub details: Arc<dyn TaskDetailsRepo>,
    pub sprints: Arc<dyn SprintRepo>,
    pub transcripts: Arc<dyn TranscriptRepo>,
}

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
    pub transcripts: TranscriptService,
}

impl Services {
    pub fn new(
        repos: Repos,
        live: LiveRegistries,
        ice: Arc<dyn IceCredentials>,
        engines: SpeechEngines,
    ) -> Self {
        let Repos {
            tasks,
            chat,
            boards,
            details,
            sprints,
            transcripts,
        } = repos;
        let calls = CallService::new(chat.clone(), live.rooms, ice);
        Self {
            presence: PresenceService::new(live.presence),
            transcripts: TranscriptService::new(
                transcripts.clone(),
                chat.clone(),
                tasks.clone(),
                calls.clone(),
                engines,
            ),
            calls,
            boards: BoardService::new(boards.clone(), chat.clone()),
            sprints: SprintService::new(sprints.clone(), boards.clone()),
            tasks: TaskService::new(tasks.clone(), boards, sprints.clone()),
            chat: ChatService::new(chat.clone(), tasks.clone()),
            details: TaskDetailsService::new(tasks.clone(), details.clone()),
            context: ContextService::new(tasks, chat, details, sprints, transcripts),
        }
    }
}
