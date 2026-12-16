//! Fake local speech engines on a random port: the "audio" is UTF-8 text, so the
//! transcription is the uploaded bytes; Ollama answers fixed notes, or 500 while broken.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use axum::{Json, Router, extract::Multipart, extract::State, http::StatusCode, routing::post};
use serde_json::{Value, json};

pub const NOTES: &str = "## Summary\nShip on Friday.\n\n## Decisions\n- Use TOTP\n\n## Action items\n- Ala: write the release notes";

#[derive(Clone, Default)]
pub struct FakeSpeech {
    pub base: String,
    pub ollama_broken: Arc<AtomicBool>,
    pub stt_calls: Arc<AtomicUsize>,
}

pub async fn spawn() -> FakeSpeech {
    let mut fake = FakeSpeech::default();
    let app = Router::new()
        .route("/v1/audio/transcriptions", post(transcribe))
        .route("/api/chat", post(chat))
        .with_state(fake.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    fake.base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    fake
}

async fn transcribe(State(fake): State<FakeSpeech>, mut form: Multipart) -> Json<Value> {
    fake.stt_calls.fetch_add(1, Ordering::SeqCst);
    let mut text = String::new();
    while let Some(field) = form.next_field().await.unwrap() {
        if field.name() == Some("file") {
            text = String::from_utf8(field.bytes().await.unwrap().to_vec()).unwrap();
        }
    }
    Json(json!({ "text": text }))
}

async fn chat(
    State(fake): State<FakeSpeech>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, StatusCode> {
    if fake.ollama_broken.load(Ordering::SeqCst) {
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }
    assert_eq!(body["stream"], false);
    Ok(Json(
        json!({ "message": { "role": "assistant", "content": NOTES } }),
    ))
}
