use async_trait::async_trait;
use uuid::Uuid;

use super::{
    Board, Channel, ColumnSpec, DomainResult, Message, NewBoard, NewMessage, NewTask, PinOutcome,
    Task, TaskFilter, TaskKey, Thread,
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
