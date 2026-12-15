//! Domain types, validation rules and repository contracts.
//! This module has no dependency on the database or HTTP layers.

mod board;
mod call;
mod error;
mod model;
mod ports;
mod validate;
mod validate_board;

pub use board::{Board, BoardPatch, Column, ColumnSpec, NewBoard};
pub use call::{
    ActiveCall, ClientMsg, MAX_PARTICIPANTS, MAX_SIGNAL_BYTES, MediaState, Participant, ServerMsg,
    validate_participant_name,
};
pub use error::{DomainError, DomainResult};
pub use model::{
    Channel, Message, NewMessage, NewTask, PinOutcome, Task, TaskContext, TaskFilter, TaskKey,
    TaskPatch, Thread,
};
pub use ports::{BoardRepo, CallRooms, ChatRepo, PeerOutbox, TaskRepo};
pub use validate::{
    validate_channel_name, validate_new_message, validate_new_task, validate_patch,
};
pub use validate_board::{
    validate_board_patch, validate_board_slug, validate_columns, validate_new_board,
};
