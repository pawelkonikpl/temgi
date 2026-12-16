//! `POST {base}/audio/transcriptions` (OpenAI-compatible), as served by speaches or whisper.cpp.

use std::time::Duration;

use async_trait::async_trait;
use reqwest::multipart::{Form, Part};
use serde::Deserialize;

use super::{http_client, unavailable};
use crate::domain::{DomainResult, SpeechToText};

const TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, Clone)]
pub struct WhisperSettings {
    /// Base URL ending in `/v1`, e.g. `http://whisper:8000/v1`.
    pub url: String,
    pub model: String,
    /// ISO 639-1 code such as `en`; `None` lets the model detect it.
    pub language: Option<String>,
}

pub struct WhisperStt {
    settings: WhisperSettings,
    http: reqwest::Client,
}

#[derive(Deserialize)]
struct TranscriptionResponse {
    text: String,
}

impl WhisperStt {
    pub fn new(settings: WhisperSettings) -> anyhow::Result<Self> {
        Ok(Self {
            settings,
            http: http_client(TIMEOUT)?,
        })
    }
}

#[async_trait]
impl SpeechToText for WhisperStt {
    async fn transcribe(&self, audio: Vec<u8>, content_type: &str) -> DomainResult<String> {
        let extension = if content_type.starts_with("audio/ogg") {
            "ogg"
        } else {
            "webm"
        };
        let file = Part::bytes(audio)
            .file_name(format!("chunk.{extension}"))
            .mime_str(content_type)
            .map_err(|e| unavailable("speech-to-text", e))?;
        let mut form = Form::new()
            .part("file", file)
            .text("model", self.settings.model.clone())
            .text("response_format", "json");
        if let Some(language) = &self.settings.language {
            form = form.text("language", language.clone());
        }
        let url = format!(
            "{}/audio/transcriptions",
            self.settings.url.trim_end_matches('/')
        );
        let response = self
            .http
            .post(url)
            .multipart(form)
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| unavailable("speech-to-text", e))?;
        let body: TranscriptionResponse = response
            .json()
            .await
            .map_err(|e| unavailable("speech-to-text", e))?;
        Ok(body.text.trim().to_string())
    }
}
