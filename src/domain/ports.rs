use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use super::{
    ActiveCall, Board, Channel, ColumnSpec, CurrentUser, DomainResult, MediaState, Message,
    NewBoard, NewMessage, NewTask, Participant, PinOutcome, PresenceChange, PresenceUpdate,
    PresenceUser, ServerMsg, ServerPresenceMsg, Task, TaskFilter, TaskKey, Thread,
};

/// Storage contract for tasks. Inputs are already validated by the service layer.
#[async_trait]
pub trait TaskRepo: Send + Sync {
    /// `task.board` and `task.status` must name an existing board and one of its columns.
    async fn create(&self, task: &NewTask) -> DomainResult<Task>;
    /// Returns tasks ordered by key; board and status filter when given.
    async fn list(&self, filter: &TaskFilter) -> DomainResult<Vec<Task>>;
    /// Returns `NotFound` when no task has this key.
    async fn get(&self, key: TaskKey) -> DomainResult<Task>;
    /// Persists the whole task (fields already merged by the caller);
    /// `task.status` must be a column key of the task's board.
    async fn update(&self, task: &Task) -> DomainResult<Task>;
}

/// Storage contract for channels, messages and pins.
#[async_trait]
pub trait ChatRepo: Send + Sync {
    /// Returns `Conflict` when the name is taken.
    async fn create_channel(&self, name: &str) -> DomainResult<Channel>;
    async fn list_channels(&self) -> DomainResult<Vec<Channel>>;
    /// Returns `NotFound` when no channel has this name.
    async fn channel_by_name(&self, name: &str) -> DomainResult<Channel>;
    async fn insert_message(&self, channel_id: Uuid, msg: &NewMessage) -> DomainResult<Message>;
    /// Messages of a channel in chronological order.
    async fn list_messages(&self, channel_id: Uuid) -> DomainResult<Vec<Message>>;
    /// Returns `NotFound` when the message does not exist.
    async fn get_message(&self, id: Uuid) -> DomainResult<Message>;
    /// Idempotent: pinning the same pair twice returns `AlreadyPinned`.
    async fn pin(&self, task_id: Uuid, message_id: Uuid) -> DomainResult<PinOutcome>;
    /// Pinned threads of a task, ordered by pin time.
    async fn pinned_threads(&self, task_id: Uuid) -> DomainResult<Vec<Thread>>;
}

/// Storage contract for boards and their column configuration.
#[async_trait]
pub trait BoardRepo: Send + Sync {
    /// Returns `Conflict` when the slug is taken. `board.channel`, when set, names an existing channel.
    async fn create(&self, board: &NewBoard) -> DomainResult<Board>;
    /// Boards ordered by creation time.
    async fn list(&self) -> DomainResult<Vec<Board>>;
    /// Returns `NotFound` when no board has this slug.
    async fn get(&self, slug: &str) -> DomainResult<Board>;
    /// Persists name and channel of the board (fields already merged by the caller).
    async fn update(&self, board: &Board) -> DomainResult<Board>;
    /// Atomically replaces the column list (see `ColumnSpec`): same key keeps the column,
    /// new key adds one, missing key deletes one. Returns `Conflict` and changes nothing
    /// when a column to delete still holds tasks.
    async fn replace_columns(&self, board_id: Uuid, columns: &[ColumnSpec]) -> DomainResult<()>;
}

/// Delivers server messages to one connected participant. Sending to a
/// participant who has already disconnected is a silent no-op.
pub trait PeerOutbox: Send + Sync {
    fn send(&self, msg: ServerMsg);
}

/// Registry of live call rooms, keyed by channel name. Rooms exist only while
/// they have participants. All methods are atomic with respect to each other.
pub trait CallRooms: Send + Sync {
    /// Adds `peer` and returns the participants already in the room.
    /// Returns `Conflict` and changes nothing when the room holds `MAX_PARTICIPANTS`.
    fn join(
        &self,
        room: &str,
        peer: Participant,
        outbox: Arc<dyn PeerOutbox>,
    ) -> DomainResult<Vec<Participant>>;
    /// Removes the participant; the room disappears with its last participant.
    fn leave(&self, room: &str, peer_id: Uuid);
    /// Returns `NotFound` when `to` is not in the room.
    fn send_to(&self, room: &str, to: Uuid, msg: ServerMsg) -> DomainResult<()>;
    /// Sends to every participant of the room except `except`.
    fn broadcast(&self, room: &str, except: Uuid, msg: ServerMsg);
    /// Returns `NotFound` when the participant is not in the room.
    fn set_state(&self, room: &str, peer_id: Uuid, state: MediaState) -> DomainResult<()>;
    /// Participants in join order; empty when the room does not exist.
    fn participants(&self, room: &str) -> Vec<Participant>;
    /// Rooms with at least one participant, ordered by channel name.
    fn active(&self) -> Vec<ActiveCall>;
}

/// Delivers presence messages to one connection; a no-op once it has closed.
pub trait PresenceOutbox: Send + Sync {
    fn send(&self, msg: ServerPresenceMsg);
}

/// Registry of open presence connections, grouped by user name.
/// All methods are atomic with respect to each other.
pub trait PresenceRegistry: Send + Sync {
    /// Registers connection `conn` of `user` (signed in; keyed by `user.id`).
    /// Returns `Changed` when the user came online or their effective status or text changed.
    fn connect(
        &self,
        conn: Uuid,
        user: &CurrentUser,
        update: PresenceUpdate,
        outbox: Arc<dyn PresenceOutbox>,
    ) -> PresenceChange;
    /// Replaces the status of one connection; it becomes the user's latest one.
    /// Returns `NotFound` when the connection is not registered.
    fn update(&self, conn: Uuid, update: PresenceUpdate) -> DomainResult<PresenceChange>;
    /// Removes the connection; `Offline` when it was the user's last one. Unknown ids are ignored.
    fn disconnect(&self, conn: Uuid) -> PresenceChange;
    /// Online users: online and huddle first, then focus, then away; by name within a group.
    fn list(&self) -> Vec<PresenceUser>;
    /// Sends to every connection except `except`.
    fn broadcast(&self, except: Uuid, msg: ServerPresenceMsg);
}
