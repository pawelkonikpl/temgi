//! Local speech engines: an OpenAI-compatible speech-to-text server (Whisper, e.g. speaches
//! or whisper.cpp) and Ollama for summaries. Neither needs the internet or a paid API.

mod ollama;
mod whisper;

pub use ollama::{OllamaSettings, OllamaSummarizer};
pub use whisper::{WhisperSettings, WhisperStt};

use std::time::Duration;

use crate::domain::DomainError;

/// A client that reaches local services directly, never through HTTP(S)_PROXY.
fn http_client(timeout: Duration) -> anyhow::Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .no_proxy()
        .timeout(timeout)
        .build()?)
}

fn unavailable(engine: &str, err: impl std::fmt::Display) -> DomainError {
    tracing::warn!(engine, error = %err, "speech engine failed");
    DomainError::Internal(format!("{engine} is unavailable"))
}
