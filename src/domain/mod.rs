//! Domain types, validation rules and repository contracts.
//! This module has no dependency on the database or HTTP layers.

mod auth;
mod auth_ports;
mod board;
mod board_access;
mod board_admin;
mod call;
mod details;
mod directory;
mod error;
mod ice;
mod model;
mod ports;
mod presence;
mod sprint;
mod task_fields;
mod transcript;
mod transcript_ports;
mod validate;
mod validate_board;
mod validate_details;
mod validate_sprint;

pub use auth::{
    AuthError, CurrentUser, DEFAULT_ADMIN_ROLE, IdentityClaims, LoginTransaction, MAX_USER_NAME,
    Session, TokenSet, constant_time_eq,
};
pub use auth_ports::{Clock, IdentityProvider, SessionStore, SystemClock, TokenVerifier};
pub use board::{Board, BoardPatch, Column, ColumnSpec, NewBoard};
pub use board_access::{
    AccessRule, AccessRuleSpec, BoardAccess, MAX_ACCESS_RULES, RuleKind, Visibility, parse_rules,
};
pub use board_admin::{AdminBoard, AdminBoardPatch, NewAdminBoard};
pub use call::{
    ActiveCall, ClientMsg, MAX_PARTICIPANTS, MAX_SIGNAL_BYTES, MediaState, Participant, ServerMsg,
    validate_participant_name,
};
pub use details::{Comment, Criterion, CriterionPatch, NewComment, NewCriterion, TaskDetailsRepo};
pub use directory::{DIRECTORY_LIMIT, DirectoryGroup, DirectoryUser, IdentityDirectory};
pub use error::{DomainError, DomainResult};
pub use ice::{IceCredentials, IceServer};
pub use model::{
    Channel, Message, NewMessage, NewTask, PinOutcome, Task, TaskContext, TaskFilter, TaskKey,
    TaskPatch, Thread,
};
pub use ports::{
    BoardRepo, CallRooms, ChatRepo, PeerOutbox, PresenceOutbox, PresenceRegistry, TaskRepo,
};
pub use presence::{
    ClientPresenceMsg, MAX_PRESENCE_BYTES, PresenceChange, PresenceStatus, PresenceUpdate,
    PresenceUser, ServerPresenceMsg, validate_presence_name, validate_presence_update,
};
pub use sprint::{NewSprint, Sprint, SprintDraft, SprintPatch, SprintRepo, SprintState};
pub use task_fields::{
    MAX_LABELS, Priority, normalize_label, normalize_labels, not_null, nullable,
};
pub use transcript::{
    AudioChunk, MAX_CHUNK_BYTES, MAX_CHUNK_MS, Segment, Transcript, TranscriptStatus,
    validate_chunk,
};
pub use transcript_ports::{SpeechToText, Summarizer, TranscriptRepo};
pub use validate::{
    validate_channel_name, validate_new_message, validate_new_task, validate_patch,
};
pub use validate_board::{
    validate_board_patch, validate_board_slug, validate_columns, validate_new_board,
};
pub use validate_details::{
    MAX_CRITERIA, validate_criterion_patch, validate_criterion_text, validate_new_comment,
};
pub use validate_sprint::{apply_sprint_patch, parse_sprint_id, validate_new_sprint};
