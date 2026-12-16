//! `POST {url}/api/chat` on Ollama, asking a local model for the meeting notes.

use std::time::Duration;

use async_trait::async_trait;
use serde::Deserialize;
use serde_json::json;

use super::{http_client, unavailable};
use crate::domain::{DomainResult, Summarizer};

const TIMEOUT: Duration = Duration::from_secs(120);

const PROMPT: &str = "You write meeting notes for a software team. You get the transcript of a \
call, one line per utterance as `[time] Speaker: text`. Answer in Markdown with exactly three \
sections: `## Summary` (2-4 sentences), `## Decisions` (bullet list, or `- None`) and \
`## Action items` (bullet list of `Owner: task`, or `- None`). Use only facts from the \
transcript; do not invent names, dates or ticket keys. Keep ticket keys such as TEM-12 as written.";

#[derive(Debug, Clone)]
pub struct OllamaSettings {
    /// E.g. `http://ollama:11434`.
    pub url: String,
    pub model: String,
}

pub struct OllamaSummarizer {
    settings: OllamaSettings,
    http: reqwest::Client,
}

#[derive(Deserialize)]
struct ChatResponse {
    message: ChatMessage,
}

#[derive(Deserialize)]
struct ChatMessage {
    content: String,
}

impl OllamaSummarizer {
    pub fn new(settings: OllamaSettings) -> anyhow::Result<Self> {
        Ok(Self {
            settings,
            http: http_client(TIMEOUT)?,
        })
    }
}

#[async_trait]
impl Summarizer for OllamaSummarizer {
    async fn summarize(&self, transcript: &str) -> DomainResult<String> {
        let body = json!({
            "model": self.settings.model,
            "stream": false,
            "messages": [
                {"role": "system", "content": PROMPT},
                {"role": "user", "content": transcript},
            ],
        });
        let url = format!("{}/api/chat", self.settings.url.trim_end_matches('/'));
        let response = self
            .http
            .post(url)
            .json(&body)
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| unavailable("Ollama", e))?;
        let chat: ChatResponse = response
            .json()
            .await
            .map_err(|e| unavailable("Ollama", e))?;
        let summary = chat.message.content.trim().to_string();
        if summary.is_empty() {
            return Err(unavailable("Ollama", "empty answer"));
        }
        Ok(summary)
    }
}
