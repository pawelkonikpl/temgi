//! Channels, threads, pins and the task context (`.github/task/mcp-prototype.md` 8-15).

mod common;

use reqwest::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

#[sqlx::test]
async fn channel_names_are_unique_and_validated(pool: PgPool) {
    let app = common::spawn(pool).await;
    let created = app.post("/channels", json!({"name": "backend"})).await;
    assert_eq!(created.status, StatusCode::CREATED);
    let again = app.post("/channels", json!({"name": "backend"})).await;
    assert_eq!(again.status, StatusCode::CONFLICT);
    for name in ["Backend", "a b", "-x", "", &"a".repeat(51)] {
        let reply = app.post("/channels", json!({"name": name})).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "name {name:?}");
    }
    let fifty = app.post("/channels", json!({"name": "a".repeat(50)})).await;
    assert_eq!(fifty.status, StatusCode::CREATED);
}

#[sqlx::test]
async fn the_author_is_the_signed_in_user_not_the_request_body(pool: PgPool) {
    let app = common::spawn(pool).await;
    app.post("/channels", json!({"name": "general"})).await;
    let body = json!({"author": "Bartek", "body": "hello"});
    let as_ala = app.post("/channels/general/messages", body.clone()).await;
    assert_eq!(as_ala.status, StatusCode::CREATED);
    assert_eq!(as_ala.body["author"], "Ala Nowak");
    assert_eq!(as_ala.body["author_id"], "ala-id");
    let as_bartek = app
        .as_user(Some("bartek"))
        .post("/channels/general/messages", body)
        .await;
    assert_eq!(as_bartek.body["author"], "Bartek Wiśniewski");
}

#[sqlx::test]
async fn rejects_bad_messages(pool: PgPool) {
    let app = common::spawn(pool).await;
    let missing = app
        .post("/channels/nope/messages", json!({"body": "hi"}))
        .await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    app.post("/channels", json!({"name": "general"})).await;
    let blank = app
        .post("/channels/general/messages", json!({"body": "  "}))
        .await;
    assert_eq!(blank.status, StatusCode::BAD_REQUEST);
    let long = json!({"body": "a".repeat(4001)});
    let too_long = app.post("/channels/general/messages", long).await;
    assert_eq!(too_long.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn replies_nest_only_one_level_and_stay_in_their_channel(pool: PgPool) {
    let app = common::spawn(pool).await;
    let root = app
        .message("backend", "How should login handle 2FA?", None)
        .await;
    let reply = app.message("backend", "TOTP first", Some(&root)).await;
    let nested = app
        .post(
            "/channels/backend/messages",
            json!({"body": "y", "parent_id": reply}),
        )
        .await;
    assert_eq!(nested.status, StatusCode::BAD_REQUEST);
    app.post("/channels", json!({"name": "other"})).await;
    let cross = app
        .post(
            "/channels/other/messages",
            json!({"body": "y", "parent_id": root}),
        )
        .await;
    assert_eq!(cross.status, StatusCode::BAD_REQUEST);
    let listed = app.get("/channels/backend/messages").await;
    assert_eq!(listed.body.as_array().unwrap().len(), 2);
}

#[sqlx::test]
async fn pinning_is_idempotent_and_only_for_root_messages(pool: PgPool) {
    let app = common::spawn(pool).await;
    let key = app.task("default", "Login").await;
    let root = app
        .message("backend", "How should login handle 2FA?", None)
        .await;
    let reply = app
        .message("backend", "TOTP first, SMS later", Some(&root))
        .await;
    let pins = format!("/tasks/{key}/pins");
    let first = app.post(&pins, json!({"message_id": root})).await;
    assert_eq!(first.status, StatusCode::CREATED);
    let again = app.post(&pins, json!({"message_id": root})).await;
    assert_eq!(again.status, StatusCode::OK);
    let of_reply = app.post(&pins, json!({"message_id": reply})).await;
    assert_eq!(of_reply.status, StatusCode::BAD_REQUEST);
    let unknown = app
        .post(
            &pins,
            json!({"message_id": "00000000-0000-0000-0000-000000000000"}),
        )
        .await;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn the_context_holds_pinned_threads_with_replies_in_order(pool: PgPool) {
    let app = common::spawn(pool).await;
    let pinned = app.task("default", "Login").await;
    let other = app.task("default", "Signup").await;
    let root = app
        .message("backend", "How should login handle 2FA?", None)
        .await;
    app.message("backend", "TOTP first, SMS later", Some(&root))
        .await;
    app.message("backend", "Agreed", Some(&root)).await;
    app.post(
        &format!("/tasks/{pinned}/pins"),
        json!({"message_id": root}),
    )
    .await;
    let ctx = app.get(&format!("/tasks/{pinned}/context")).await;
    assert_eq!(ctx.status, StatusCode::OK);
    let thread = &ctx.body["threads"][0];
    assert_eq!(thread["channel"], "backend");
    let replies: Vec<&Value> = thread["replies"].as_array().unwrap().iter().collect();
    assert_eq!(replies[0]["body"], "TOTP first, SMS later");
    assert_eq!(replies[1]["body"], "Agreed");
    let empty = app.get(&format!("/tasks/{other}/context")).await;
    assert_eq!(empty.body["threads"], json!([]));
    let missing = app.get("/tasks/TEM-999/context").await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
}
