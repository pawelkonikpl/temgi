//! Huddle transcription use cases: switching it on and off, turning chunks into segments,
//! writing the summary after the huddle and pinning transcripts to tasks.

use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use uuid::Uuid;

use super::CallService;
use super::access::BoardGate;
use super::transcript_notes::{NOTES_AUTHOR, channel_note};
use crate::domain::{
    AudioChunk, ChatRepo, CurrentUser, DomainError, DomainResult, NewMessage, Segment, ServerMsg,
    SpeechToText, Summarizer, Transcript, TranscriptRepo, TranscriptStatus, validate_chunk,
};

/// The engines; without speech-to-text transcription is off, without a summarizer the
/// transcript is kept and marked `summary_failed`.
#[derive(Clone, Default)]
pub struct SpeechEngines {
    pub stt: Option<Arc<dyn SpeechToText>>,
    pub summarizer: Option<Arc<dyn Summarizer>>,
    /// How long after "stop" late chunks may still arrive before the summary is written.
    pub grace: Duration,
}

#[derive(Clone)]
pub struct TranscriptService {
    repo: Arc<dyn TranscriptRepo>,
    chat: Arc<dyn ChatRepo>,
    tasks: BoardGate,
    calls: CallService,
    engines: SpeechEngines,
}

impl TranscriptService {
    pub fn new(
        repo: Arc<dyn TranscriptRepo>,
        chat: Arc<dyn ChatRepo>,
        tasks: BoardGate,
        calls: CallService,
        engines: SpeechEngines,
    ) -> Self {
        Self {
            repo,
            chat,
            tasks,
            calls,
            engines,
        }
    }

    pub fn enabled(&self) -> bool {
        self.engines.stt.is_some()
    }

    /// Switches transcription of the channel's huddle on or off; only participants may.
    /// Turning it on twice returns the running transcript; off when it is off is a no-op.
    pub async fn set(
        &self,
        channel: &str,
        user: &CurrentUser,
        on: bool,
    ) -> DomainResult<Option<Transcript>> {
        if !self.enabled() {
            return Err(DomainError::Conflict(
                "transcription is not configured on this server".into(),
            ));
        }
        let channel_id = self.chat.channel_by_name(channel).await?.id;
        if !self.calls.is_in_room(channel, &user.id) {
            return Err(DomainError::Forbidden(
                "join the huddle to change transcription".into(),
            ));
        }
        let current = self.repo.recording(channel_id).await?;
        match (on, current) {
            (true, Some(t)) => Ok(Some(t)),
            (true, None) => {
                let t = self.repo.create(channel_id, &user.name, &user.id).await?;
                self.announce(channel, true, &user.name, Some(t.id));
                Ok(Some(t))
            }
            (false, Some(t)) => {
                self.stop(channel, t.id, &user.name).await?;
                Ok(Some(self.repo.get(t.id).await?))
            }
            (false, None) => Ok(None),
        }
    }

    /// The message a participant gets right after joining when transcription is on.
    pub async fn welcome_note(&self, channel: &str) -> Option<ServerMsg> {
        let channel_id = self.chat.channel_by_name(channel).await.ok()?.id;
        let t = self.repo.recording(channel_id).await.ok()??;
        Some(ServerMsg::Transcription {
            on: true,
            by: t.started_by,
            transcript_id: Some(t.id),
        })
    }

    /// Called when the last participant left: a huddle nobody is in stops transcribing.
    pub async fn room_closed(&self, channel: &str) {
        let Ok(c) = self.chat.channel_by_name(channel).await else {
            return;
        };
        if let Ok(Some(t)) = self.repo.recording(c.id).await
            && let Err(e) = self.stop(channel, t.id, "the huddle ending").await
        {
            tracing::warn!(error = %e, "could not stop the transcript of an empty huddle");
        }
    }

    async fn stop(&self, channel: &str, id: Uuid, by: &str) -> DomainResult<()> {
        if self.repo.stop(id, Utc::now()).await? {
            self.announce(channel, false, by, Some(id));
            let service = self.clone();
            tokio::spawn(async move {
                tokio::time::sleep(service.engines.grace).await;
                if let Err(e) = service.summarize(id).await {
                    tracing::warn!(error = %e, %id, "could not finish the transcript");
                }
            });
        }
        Ok(())
    }

    fn announce(&self, channel: &str, on: bool, by: &str, transcript_id: Option<Uuid>) {
        let msg = ServerMsg::Transcription {
            on,
            by: by.to_string(),
            transcript_id,
        };
        self.calls.broadcast_all(channel, msg);
    }

    /// Transcribes one chunk of the user's own microphone. `Ok(None)` for silence.
    /// Chunks are accepted while recording, and after "stop" only when they started before it.
    pub async fn add_chunk(
        &self,
        channel: &str,
        user: &CurrentUser,
        chunk: AudioChunk,
    ) -> DomainResult<Option<Segment>> {
        validate_chunk(&chunk)?;
        let Some(stt) = &self.engines.stt else {
            return Err(DomainError::Conflict(
                "transcription is not configured on this server".into(),
            ));
        };
        let channel_id = self.chat.channel_by_name(channel).await?.id;
        let target = self.chunk_target(channel, channel_id, user, &chunk).await?;
        let text = stt.transcribe(chunk.bytes, &chunk.content_type).await?;
        if text.is_empty() {
            return Ok(None);
        }
        let segment = Segment {
            author: user.name.clone(),
            author_id: user.id.clone(),
            started_at: chunk.started_at,
            text,
        };
        self.repo.add_segment(target, &segment).await?;
        Ok(Some(segment))
    }

    async fn chunk_target(
        &self,
        channel: &str,
        channel_id: Uuid,
        user: &CurrentUser,
        chunk: &AudioChunk,
    ) -> DomainResult<Uuid> {
        let latest = self.repo.list(channel_id).await?.into_iter().next();
        match latest {
            Some(t) if t.status == TranscriptStatus::Recording => {
                if self.calls.is_in_room(channel, &user.id) {
                    Ok(t.id)
                } else {
                    Err(DomainError::Forbidden(
                        "only huddle participants may send audio".into(),
                    ))
                }
            }
            Some(t)
                if t.status == TranscriptStatus::Processing
                    && t.ended_at.is_some_and(|end| chunk.started_at <= end) =>
            {
                Ok(t.id)
            }
            _ => Err(DomainError::Conflict(
                "transcription is off in this huddle".into(),
            )),
        }
    }

    /// Writes the summary and posts the notes to the channel. A transcript without speech
    /// ends `done` without a post.
    async fn summarize(&self, id: Uuid) -> DomainResult<Transcript> {
        let t = self.repo.get(id).await?;
        if t.segments.is_empty() {
            self.repo.finish(id, TranscriptStatus::Done, None).await?;
            return self.repo.get(id).await;
        }
        let summary = match &self.engines.summarizer {
            Some(s) => s.summarize(&t.plain_text()).await.ok(),
            None => None,
        };
        let status = if summary.is_some() {
            TranscriptStatus::Done
        } else {
            TranscriptStatus::SummaryFailed
        };
        self.repo.finish(id, status, summary.as_deref()).await?;
        let t = self.repo.get(id).await?;
        self.post_notes(&t).await?;
        Ok(t)
    }

    async fn post_notes(&self, t: &Transcript) -> DomainResult<()> {
        let channel = self.chat.channel_by_name(&t.channel).await?;
        let msg = NewMessage {
            author: NOTES_AUTHOR.into(),
            author_id: None,
            body: channel_note(t),
            parent_id: None,
        };
        self.chat.insert_message(channel.id, &msg).await.map(|_| ())
    }

    /// Writes the summary again after `summary_failed` (e.g. once Ollama is running).
    pub async fn retry_summary(&self, id: Uuid) -> DomainResult<Transcript> {
        let t = self.repo.get(id).await?;
        if t.status != TranscriptStatus::SummaryFailed {
            return Err(DomainError::Conflict(format!(
                "transcript is {}, not summary_failed",
                t.status
            )));
        }
        let Some(summarizer) = &self.engines.summarizer else {
            return Err(DomainError::Conflict(
                "no summarizer is configured (OLLAMA_URL)".into(),
            ));
        };
        let summary = summarizer.summarize(&t.plain_text()).await?;
        self.repo
            .finish(id, TranscriptStatus::Done, Some(&summary))
            .await?;
        let t = self.repo.get(id).await?;
        self.post_notes(&t).await?;
        Ok(t)
    }

    pub async fn get(&self, id: Uuid) -> DomainResult<Transcript> {
        self.repo.get(id).await
    }

    pub async fn list(&self, channel: &str) -> DomainResult<Vec<Transcript>> {
        let channel = self.chat.channel_by_name(channel).await?;
        self.repo.list(channel.id).await
    }

    /// Idempotent; returns whether a new pin was created. Only finished transcripts.
    pub async fn pin(
        &self,
        user: &CurrentUser,
        task_key: &str,
        transcript_id: Uuid,
    ) -> DomainResult<bool> {
        let task = self.tasks.task(user, task_key).await?;
        let t = self.repo.get(transcript_id).await?;
        if matches!(
            t.status,
            TranscriptStatus::Recording | TranscriptStatus::Processing
        ) {
            return Err(DomainError::Validation(
                "the transcript is not finished yet".into(),
            ));
        }
        self.repo.pin(task.id, transcript_id).await
    }
}
