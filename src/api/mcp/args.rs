//! Arguments of the MCP tools.

use rmcp::{schemars, schemars::JsonSchema};
use serde::Deserialize;

#[derive(Deserialize, JsonSchema)]
pub struct ListTasksArgs {
    /// Optional board slug; list_boards shows the boards.
    pub board: Option<String>,
    /// Optional column key of that board; requires `board`.
    pub status: Option<String>,
    /// Optional sprint id of that board (see list_sprints); requires `board`.
    pub sprint: Option<String>,
    /// Optional priority: low, medium, high or urgent.
    pub priority: Option<String>,
    /// Optional label, e.g. "bug"; only tasks carrying it.
    pub label: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct BoardArgs {
    /// Board slug; list_boards shows the boards.
    pub board: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct TaskKeyArgs {
    /// Task key, e.g. TEM-1.
    pub task_key: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct PostMessageArgs {
    /// Channel name, e.g. backend.
    pub channel: String,
    /// Message text.
    pub body: String,
    /// Root message id to reply in its thread; omit to start a new thread.
    pub parent_id: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct PinThreadArgs {
    /// Task key, e.g. TEM-1.
    pub task_key: String,
    /// Id of the thread's root message.
    pub message_id: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct ChannelArgs {
    /// Channel name, e.g. backend.
    pub channel: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct TranscriptArgs {
    /// Transcript id from list_transcripts.
    pub transcript_id: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct PinTranscriptArgs {
    /// Task key, e.g. TEM-1.
    pub task_key: String,
    /// Transcript id from list_transcripts.
    pub transcript_id: String,
}
