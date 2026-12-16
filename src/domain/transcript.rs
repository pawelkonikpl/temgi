//! Huddle transcripts (`.github/task/transcripts.md`): each participant's own microphone is
//! recorded in short chunks, turned into text by a speech-to-text engine and summarized.

use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use super::{DomainError, DomainResult};

/// Largest audio chunk accepted, in bytes.
pub const MAX_CHUNK_BYTES: usize = 2 * 1024 * 1024;
/// Longest audio chunk accepted, in milliseconds.
pub const MAX_CHUNK_MS: u32 = 20_000;
/// Container formats a chunk may use (MediaRecorder output in Chromium and Firefox).
const CHUNK_TYPES: [&str; 2] = ["audio/webm", "audio/ogg"];

/// Lifecycle of a transcript.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TranscriptStatus {
    /// Participants are uploading chunks.
    Recording,
    /// Stopped; late chunks may still land, then the summary is written.
    Processing,
    /// Summary written and posted to the channel.
    Done,
    /// The summarizer failed or is not configured; the text is kept, the summary can be retried.
    SummaryFailed,
}

impl TranscriptStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Recording => "recording",
            Self::Processing => "processing",
            Self::Done => "done",
            Self::SummaryFailed => "summary_failed",
        }
    }
}

impl fmt::Display for TranscriptStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for TranscriptStatus {
    type Err = DomainError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "recording" => Ok(Self::Recording),
            "processing" => Ok(Self::Processing),
            "done" => Ok(Self::Done),
            "summary_failed" => Ok(Self::SummaryFailed),
            _ => Err(DomainError::Internal(format!(
                "unknown transcript status {s}"
            ))),
        }
    }
}

/// What one participant said in one chunk.
#[derive(Debug, Clone, Serialize)]
pub struct Segment {
    pub author: String,
    pub author_id: String,
    pub started_at: DateTime<Utc>,
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Transcript {
    pub id: Uuid,
    pub channel: String,
    pub started_by: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub status: TranscriptStatus,
    /// Markdown with Summary / Decisions / Action items, once written.
    pub summary: Option<String>,
    /// Ordered by `started_at`; empty in listings.
    pub segments: Vec<Segment>,
}

impl Transcript {
    /// Distinct speakers in order of first appearance.
    pub fn speakers(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for s in &self.segments {
            if !out.contains(&s.author.as_str()) {
                out.push(&s.author);
            }
        }
        out
    }

    /// `[10:02] Ala Nowak: text` lines, the input of the summarizer.
    pub fn plain_text(&self) -> String {
        self.segments
            .iter()
            .map(|s| {
                format!(
                    "[{}] {}: {}",
                    s.started_at.format("%H:%M"),
                    s.author,
                    s.text
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// An uploaded audio chunk, before validation.
#[derive(Debug, Clone)]
pub struct AudioChunk {
    pub bytes: Vec<u8>,
    /// MIME type as sent; parameters such as `;codecs=opus` are allowed.
    pub content_type: String,
    pub started_at: DateTime<Utc>,
    pub duration_ms: u32,
}

/// Checks size, duration and format of a chunk.
pub fn validate_chunk(chunk: &AudioChunk) -> DomainResult<()> {
    if chunk.bytes.is_empty() || chunk.bytes.len() > MAX_CHUNK_BYTES {
        return Err(DomainError::Validation(format!(
            "audio chunk must be 1 byte to {MAX_CHUNK_BYTES} bytes"
        )));
    }
    if chunk.duration_ms == 0 || chunk.duration_ms > MAX_CHUNK_MS {
        return Err(DomainError::Validation(format!(
            "audio chunk must last 1 ms to {MAX_CHUNK_MS} ms"
        )));
    }
    let base = chunk.content_type.split(';').next().unwrap_or("").trim();
    if !CHUNK_TYPES.contains(&base.to_ascii_lowercase().as_str()) {
        return Err(DomainError::Validation(format!(
            "unsupported audio type '{}', expected audio/webm or audio/ogg",
            chunk.content_type
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(bytes: usize, ms: u32, kind: &str) -> AudioChunk {
        AudioChunk {
            bytes: vec![1; bytes],
            content_type: kind.into(),
            started_at: Utc::now(),
            duration_ms: ms,
        }
    }

    #[test]
    fn accepts_webm_and_ogg_up_to_the_limits() {
        assert!(
            validate_chunk(&chunk(
                MAX_CHUNK_BYTES,
                MAX_CHUNK_MS,
                "audio/webm;codecs=opus"
            ))
            .is_ok()
        );
        assert!(validate_chunk(&chunk(10, 1, "audio/ogg")).is_ok());
    }

    #[test]
    fn rejects_big_long_empty_or_foreign_chunks() {
        for c in [
            chunk(MAX_CHUNK_BYTES + 1, 1000, "audio/webm"),
            chunk(0, 1000, "audio/webm"),
            chunk(10, MAX_CHUNK_MS + 1, "audio/webm"),
            chunk(10, 0, "audio/webm"),
            chunk(10, 1000, "audio/mp4"),
            chunk(10, 1000, "video/webm"),
        ] {
            assert!(
                validate_chunk(&c).is_err(),
                "{} bytes {} ms {}",
                c.bytes.len(),
                c.duration_ms,
                c.content_type
            );
        }
    }
}
