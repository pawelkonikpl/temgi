//! Huddle transcription (`.github/task/transcripts.md`, R1-R8), against fake local engines.

mod common;

use std::sync::atomic::Ordering;
use std::time::Duration;

use chrono::{Duration as Span, Utc};
use common::fake_speech::{self, FakeSpeech, NOTES};
use common::huddle::Huddle;
use common::mcp::McpClient;
use common::{Reply, TestApp};
use reqwest::{Method, StatusCode, multipart};
use serde_json::{Value, json};
use sqlx::PgPool;
use temgi::config_speech::SpeechOptions;
use temgi::infra::speech::{OllamaSettings, WhisperSettings};

async fn setup(pool: PgPool) -> (TestApp, FakeSpeech) {
    let fake = fake_speech::spawn().await;
    let speech = SpeechOptions {
        stt: Some(WhisperSettings {
            url: format!("{}/v1", fake.base),
            model: "fake-whisper".into(),
            language: Some("en".into()),
        }),
        ollama: Some(OllamaSettings {
            url: fake.base.clone(),
            model: "fake".into(),
        }),
        grace: Duration::ZERO,
    };
    let app = common::spawn_with(pool, speech).await;
    app.post("/channels", json!({"name": "standup"})).await;
    (app, fake)
}

async fn switch(app: &TestApp, on: bool) -> Reply {
    app.post("/channels/standup/call/transcript", json!({"on": on}))
        .await
}

/// Uploads `text` as the "audio" of a chunk that started `ago` before now.
async fn chunk_at(
    app: &TestApp,
    text: &str,
    kind: &str,
    ms: u32,
    started: chrono::DateTime<Utc>,
) -> Reply {
    let part = multipart::Part::bytes(text.as_bytes().to_vec())
        .file_name("c.webm")
        .mime_str(kind)
        .unwrap();
    let form = multipart::Form::new()
        .part("audio", part)
        .text("started_at", started.to_rfc3339())
        .text("duration_ms", ms.to_string());
    let req = app
        .request(Method::POST, "/channels/standup/call/transcript/chunks")
        .multipart(form);
    app.send(req).await
}

async fn chunk(app: &TestApp, text: &str) -> Reply {
    chunk_at(
        app,
        text,
        "audio/webm;codecs=opus",
        15_000,
        Utc::now() - Span::seconds(1),
    )
    .await
}

/// Polls until the transcript leaves `processing`.
async fn finished(app: &TestApp, id: &str) -> Value {
    for _ in 0..50 {
        let t = app.get(&format!("/transcripts/{id}")).await.body;
        if t["status"] != "processing" && t["status"] != "recording" {
            return t;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("transcript {id} did not finish");
}

#[sqlx::test]
async fn without_engines_transcription_is_off(pool: PgPool) {
    let app = common::spawn(pool).await;
    app.post("/channels", json!({"name": "standup"})).await;
    let config = app.get("/call-config").await.body;
    assert_eq!(config["transcription"]["enabled"], false);
    let _huddle = Huddle::join(&app, "standup", "ala").await;
    assert_eq!(switch(&app, true).await.status, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn only_participants_switch_and_everyone_is_told(pool: PgPool) {
    let (app, _fake) = setup(pool).await;
    assert_eq!(
        app.get("/call-config").await.body["transcription"]["enabled"],
        true
    );
    assert_eq!(
        switch(&app, true).await.status,
        StatusCode::FORBIDDEN,
        "not in the huddle"
    );
    let missing = app
        .post("/channels/nope/call/transcript", json!({"on": true}))
        .await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    let mut ala = Huddle::join(&app, "standup", "ala").await;
    let mut bartek = Huddle::join(&app, "standup", "bartek").await;
    let on = switch(&app, true).await;
    assert_eq!(on.status, StatusCode::OK);
    let id = on.body["transcript"]["id"].clone();
    for huddle in [&mut ala, &mut bartek] {
        let note = huddle.next_of("transcription").await;
        assert_eq!(
            (note["on"].clone(), note["by"].clone()),
            (json!(true), json!("Ala Nowak"))
        );
        assert_eq!(note["transcript_id"], id);
    }
    let again = switch(&app, true).await;
    assert_eq!(
        again.body["transcript"]["id"], id,
        "switching on twice keeps one transcript"
    );
    let mut celina = Huddle::join(&app, "standup", "celina").await;
    let late = celina.next_of("transcription").await;
    assert_eq!(late["on"], true, "a late joiner learns it is on");
}

#[sqlx::test]
async fn chunks_become_segments_and_notes_are_posted(pool: PgPool) {
    let (app, _fake) = setup(pool).await;
    let bartek_app = app.as_user(Some("bartek"));
    let _ala = Huddle::join(&app, "standup", "ala").await;
    let _bartek = Huddle::join(&bartek_app, "standup", "bartek").await;
    let id = switch(&app, true).await.body["transcript"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let said = chunk(&app, "Let's ship on Friday.").await;
    assert_eq!(said.status, StatusCode::CREATED);
    assert_eq!(said.body["author"], "Ala Nowak");
    assert_eq!(
        chunk(&bartek_app, "Agreed, TEM-1 first.").await.status,
        StatusCode::CREATED
    );
    assert_eq!(
        chunk(&app, "   ").await.status,
        StatusCode::NO_CONTENT,
        "silence"
    );
    assert_eq!(switch(&app, false).await.status, StatusCode::OK);
    let t = finished(&app, &id).await;
    assert_eq!(t["status"], "done");
    assert_eq!(t["summary"], NOTES);
    let authors: Vec<&str> = t["segments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["author"].as_str().unwrap())
        .collect();
    assert_eq!(authors, ["Ala Nowak", "Bartek Wiśniewski"]);
    let messages = app.get("/channels/standup/messages").await.body;
    let note = messages.as_array().unwrap().last().unwrap();
    assert_eq!(note["author"], "Huddle notes");
    let body = note["body"].as_str().unwrap();
    assert!(
        body.starts_with("Huddle transcript · 1 min · Ala Nowak, Bartek Wiśniewski"),
        "{body}"
    );
    assert!(
        body.contains("Ship on Friday.") && body.ends_with(&format!("Transcript {id}")),
        "{body}"
    );
}

#[sqlx::test]
async fn rejects_bad_or_unwanted_chunks(pool: PgPool) {
    let (app, fake) = setup(pool).await;
    let _ala = Huddle::join(&app, "standup", "ala").await;
    assert_eq!(
        chunk(&app, "hello").await.status,
        StatusCode::CONFLICT,
        "transcription is off"
    );
    switch(&app, true).await;
    let now = Utc::now();
    let big = "a".repeat(3 * 1024 * 1024);
    let cases = [
        (big.as_str(), "audio/webm", 15_000),
        ("x", "audio/webm", 25_000),
        ("x", "audio/mp4", 15_000),
    ];
    for (text, kind, ms) in cases {
        let reply = chunk_at(&app, text, kind, ms, now).await;
        assert_eq!(
            reply.status,
            StatusCode::BAD_REQUEST,
            "{kind} {ms} ms {} bytes",
            text.len()
        );
    }
    let outsider = chunk(&app.as_user(Some("celina")), "sneaky").await;
    assert_eq!(outsider.status, StatusCode::FORBIDDEN);
    assert_eq!(
        fake.stt_calls.load(Ordering::SeqCst),
        0,
        "rejected audio never reaches the engine"
    );
}

#[sqlx::test]
async fn late_chunks_count_only_if_recorded_before_stop(pool: PgPool) {
    let fake = fake_speech::spawn().await;
    let speech = SpeechOptions {
        stt: Some(WhisperSettings {
            url: format!("{}/v1", fake.base),
            model: "m".into(),
            language: None,
        }),
        ollama: Some(OllamaSettings {
            url: fake.base.clone(),
            model: "m".into(),
        }),
        grace: Duration::from_secs(2),
    };
    let app = common::spawn_with(pool, speech).await;
    app.post("/channels", json!({"name": "standup"})).await;
    let _ala = Huddle::join(&app, "standup", "ala").await;
    let id = switch(&app, true).await.body["transcript"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let before_stop = Utc::now() - Span::seconds(2);
    switch(&app, false).await;
    let late = chunk_at(&app, "last words", "audio/webm", 2_000, before_stop).await;
    assert_eq!(late.status, StatusCode::CREATED);
    let after = chunk_at(
        &app,
        "too late",
        "audio/webm",
        2_000,
        Utc::now() + Span::seconds(1),
    )
    .await;
    assert_eq!(after.status, StatusCode::CONFLICT);
    let t = finished(&app, &id).await;
    assert_eq!(t["segments"][0]["text"], "last words");
}

#[sqlx::test]
async fn a_failed_summary_keeps_the_text_and_can_be_retried(pool: PgPool) {
    let (app, fake) = setup(pool).await;
    fake.ollama_broken.store(true, Ordering::SeqCst);
    let _ala = Huddle::join(&app, "standup", "ala").await;
    let id = switch(&app, true).await.body["transcript"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    chunk(&app, "We pick Postgres.").await;
    switch(&app, false).await;
    let t = finished(&app, &id).await;
    assert_eq!(t["status"], "summary_failed");
    assert_eq!(t["segments"][0]["text"], "We pick Postgres.");
    let messages = app.get("/channels/standup/messages").await.body;
    assert!(messages.to_string().contains("could not be written"));
    let still_broken = app
        .post(&format!("/transcripts/{id}/summary"), json!({}))
        .await;
    assert_eq!(still_broken.status, StatusCode::INTERNAL_SERVER_ERROR);
    fake.ollama_broken.store(false, Ordering::SeqCst);
    let retried = app
        .post(&format!("/transcripts/{id}/summary"), json!({}))
        .await;
    assert_eq!(
        (retried.status, retried.body["status"].clone()),
        (StatusCode::OK, json!("done"))
    );
    let again = app
        .post(&format!("/transcripts/{id}/summary"), json!({}))
        .await;
    assert_eq!(again.status, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn the_last_one_out_stops_the_transcript(pool: PgPool) {
    let (app, _fake) = setup(pool).await;
    let ala = Huddle::join(&app, "standup", "ala").await;
    let id = switch(&app, true).await.body["transcript"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    chunk(&app, "Bye.").await;
    ala.leave().await;
    let t = finished(&app, &id).await;
    assert_eq!(t["status"], "done");
    assert!(t["ended_at"].is_string());
}

#[sqlx::test]
async fn pinned_transcripts_join_the_task_context(pool: PgPool) {
    let (app, _fake) = setup(pool).await;
    let key = app.task("default", "Release").await;
    let _ala = Huddle::join(&app, "standup", "ala").await;
    let id = switch(&app, true).await.body["transcript"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    chunk(&app, "Release on Friday.").await;
    let pins = format!("/tasks/{key}/transcripts");
    let early = app.post(&pins, json!({"transcript_id": id})).await;
    assert_eq!(early.status, StatusCode::BAD_REQUEST, "still recording");
    switch(&app, false).await;
    finished(&app, &id).await;
    assert_eq!(
        app.post(&pins, json!({"transcript_id": id})).await.status,
        StatusCode::CREATED
    );
    assert_eq!(
        app.post(&pins, json!({"transcript_id": id})).await.status,
        StatusCode::OK
    );
    let ctx = app.get(&format!("/tasks/{key}/context")).await.body;
    assert_eq!(
        ctx["transcripts"][0]["segments"][0]["text"],
        "Release on Friday."
    );
    let mut mcp = McpClient::connect(&app).await;
    let (_, md) = mcp.tool("get_task_context", json!({"task_key": key})).await;
    assert!(
        md.contains("## Huddle transcripts") && md.contains("Ala Nowak: Release on Friday."),
        "{md}"
    );
    assert!(md.contains("Use TOTP"), "{md}");
    let (_, list) = mcp
        .tool("list_transcripts", json!({"channel": "standup"}))
        .await;
    assert!(list.contains(&id), "{list}");
    let (_, one) = mcp
        .tool("get_transcript", json!({"transcript_id": id}))
        .await;
    assert!(one.contains("Release on Friday."), "{one}");
    let listed = app.get("/channels/standup/transcripts").await.body;
    assert_eq!(listed[0]["id"], id.as_str());
}

#[sqlx::test]
async fn audio_is_never_stored(pool: PgPool) {
    let binary_columns: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM information_schema.columns \
         WHERE table_schema = 'public' AND data_type = 'bytea' \
         AND table_name <> '_sqlx_migrations'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(binary_columns, 0);
}
