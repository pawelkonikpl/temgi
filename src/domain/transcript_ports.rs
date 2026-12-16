//! Contracts of the transcript feature; `infra` implements them.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{DomainResult, Segment, Transcript, TranscriptStatus};

/// Storage of transcripts, their segments and their pins to tasks.
#[async_trait]
pub trait TranscriptRepo: Send + Sync {
    /// Starts a transcript in `recording`. Returns `Conflict` when the channel already has one
    /// recording.
    async fn create(
        &self,
        channel_id: Uuid,
        started_by: &str,
        started_by_id: &str,
    ) -> DomainResult<Transcript>;
    /// The channel's transcript in `recording`, if any.
    async fn recording(&self, channel_id: Uuid) -> DomainResult<Option<Transcript>>;
    /// Returns `NotFound` when it does not exist; includes the segments.
    async fn get(&self, id: Uuid) -> DomainResult<Transcript>;
    /// Transcripts of a channel, newest first, without segments.
    async fn list(&self, channel_id: Uuid) -> DomainResult<Vec<Transcript>>;
    async fn add_segment(&self, id: Uuid, segment: &Segment) -> DomainResult<()>;
    /// Moves `recording` to `processing` and sets `ended_at`; a no-op otherwise.
    /// Returns whether this call stopped it.
    async fn stop(&self, id: Uuid, at: DateTime<Utc>) -> DomainResult<bool>;
    async fn finish(
        &self,
        id: Uuid,
        status: TranscriptStatus,
        summary: Option<&str>,
    ) -> DomainResult<()>;
    /// Idempotent; returns whether a new pin was created.
    async fn pin(&self, task_id: Uuid, transcript_id: Uuid) -> DomainResult<bool>;
    /// Transcripts pinned to a task, with segments, in pin order.
    async fn pinned(&self, task_id: Uuid) -> DomainResult<Vec<Transcript>>;
}

/// Speech to text. `Ok("")` means silence.
#[async_trait]
pub trait SpeechToText: Send + Sync {
    async fn transcribe(&self, audio: Vec<u8>, content_type: &str) -> DomainResult<String>;
}

/// Writes the Markdown summary of a transcript's plain text.
#[async_trait]
pub trait Summarizer: Send + Sync {
    async fn summarize(&self, transcript: &str) -> DomainResult<String>;
}
