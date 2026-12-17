//! Use cases shared by the REST and MCP layers.

mod access;
mod auth;
mod auth_crypto;
#[cfg(test)]
mod auth_tests;
mod boards;
mod calls;
mod chat;
mod context;
mod details;
mod directory;
mod markdown;
mod markdown_transcripts;
mod presence;
mod sprints;
mod tasks;
mod transcript_notes;
mod transcripts;

use std::sync::Arc;

pub use access::BoardGate;
pub use auth::{AuthService, CallbackParams, LoginResult, SessionPolicy};
pub use auth_crypto::sanitize_return_to;
pub use boards::BoardService;
pub use calls::CallService;
pub use chat::ChatService;
pub use context::ContextService;
pub use details::TaskDetailsService;
pub use directory::DirectoryService;
pub use markdown::{render_boards, render_context, render_sprints, render_task_list};
pub use markdown_transcripts::{render_transcript, render_transcript_list};
pub use presence::PresenceService;
pub use sprints::SprintService;
pub use tasks::TaskService;
pub use transcripts::{SpeechEngines, TranscriptService};

use crate::domain::{
    BoardRepo, CallRooms, ChatRepo, IceCredentials, IdentityDirectory, PresenceRegistry,
    SprintRepo, TaskDetailsRepo, TaskRepo, TranscriptRepo,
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

/// Outside systems the services call besides the database.
pub struct Externals {
    pub ice: Arc<dyn IceCredentials>,
    pub engines: SpeechEngines,
    /// Keycloak's group and user directory for the admin panel; `None` when not configured.
    pub directory: Option<Arc<dyn IdentityDirectory>>,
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
    pub directory: DirectoryService,
}

impl Services {
    pub fn new(repos: Repos, live: LiveRegistries, ext: Externals) -> Self {
        let Externals {
            ice,
            engines,
            directory,
        } = ext;
        let Repos {
            tasks,
            chat,
            boards,
            details,
            sprints,
            transcripts,
        } = repos;
        let calls = CallService::new(chat.clone(), live.rooms, ice);
        let gate = BoardGate::new(boards.clone(), tasks.clone());
        Self {
            presence: PresenceService::new(live.presence),
            directory: DirectoryService::new(directory),
            transcripts: TranscriptService::new(
                transcripts.clone(),
                chat.clone(),
                gate.clone(),
                calls.clone(),
                engines,
            ),
            calls,
            boards: BoardService::new(boards, chat.clone(), gate.clone()),
            sprints: SprintService::new(sprints.clone(), gate.clone()),
            tasks: TaskService::new(tasks, gate.clone(), sprints.clone()),
            chat: ChatService::new(chat.clone(), gate.clone()),
            details: TaskDetailsService::new(gate.clone(), details.clone()),
            context: ContextService::new(gate, chat, details, sprints, transcripts),
        }
    }
}
