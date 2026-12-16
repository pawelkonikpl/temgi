//! Transcription settings: `STT_*` for the local Whisper server, `OLLAMA_URL` and
//! `SUMMARY_MODEL` for summaries. Without `STT_URL` transcription is off.

use std::time::Duration;

use anyhow::Context;

use crate::infra::speech::{OllamaSettings, WhisperSettings};

const DEFAULT_STT_MODEL: &str = "Systran/faster-whisper-small.en";
const DEFAULT_SUMMARY_MODEL: &str = "llama3.2";
const DEFAULT_GRACE_SECS: u64 = 20;
const MAX_GRACE_SECS: u64 = 120;

#[derive(Debug, Clone, Default)]
pub struct SpeechOptions {
    pub stt: Option<WhisperSettings>,
    pub ollama: Option<OllamaSettings>,
    /// Wait after "stop" for the last chunks before writing the summary.
    pub grace: Duration,
}

fn var(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

impl SpeechOptions {
    pub fn from_env() -> anyhow::Result<Self> {
        let stt = var("STT_URL").map(|url| WhisperSettings {
            url,
            model: var("STT_MODEL").unwrap_or_else(|| DEFAULT_STT_MODEL.into()),
            language: var("STT_LANGUAGE"),
        });
        let ollama = var("OLLAMA_URL").map(|url| OllamaSettings {
            url,
            model: var("SUMMARY_MODEL").unwrap_or_else(|| DEFAULT_SUMMARY_MODEL.into()),
        });
        let grace = match var("TRANSCRIPT_GRACE_SECS") {
            None => DEFAULT_GRACE_SECS,
            Some(raw) => raw
                .parse::<u64>()
                .ok()
                .filter(|s| *s <= MAX_GRACE_SECS)
                .with_context(|| {
                    format!("TRANSCRIPT_GRACE_SECS must be 0-{MAX_GRACE_SECS}, not {raw:?}")
                })?,
        };
        Ok(Self {
            stt,
            ollama,
            grace: Duration::from_secs(grace),
        })
    }
}
