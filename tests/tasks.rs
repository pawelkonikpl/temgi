//! Tasks on boards (`.github/task/mcp-prototype.md` 1-7 and 19, `board-ui.md` B8-B10, B14).

mod common;

use std::collections::HashSet;

use reqwest::StatusCode;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn a_new_task_gets_the_next_key_and_lands_in_the_first_column(pool: PgPool) {
    let app = common::spawn(pool).await;
    app.board("s31", &["todo", "in_review"]).await;
    let first = app
        .post("/tasks", json!({"board": "s31", "title": "Login"}))
        .await;
    assert_eq!(first.status, StatusCode::CREATED);
    assert_eq!(first.body["key"], "TEM-1");
    assert_eq!(first.body["status"], "todo");
    assert_eq!(first.body["sprint"], serde_json::Value::Null);
    let second = app
        .post(
            "/tasks",
            json!({"board": "s31", "title": "Signup", "description": "OAuth flow"}),
        )
        .await;
    assert_eq!(second.body["key"], "TEM-2");
    assert_eq!(second.body["description"], "OAuth flow");
}

#[sqlx::test]
async fn rejects_invalid_new_tasks(pool: PgPool) {
    let app = common::spawn(pool).await;
    let cases = [
        json!({"board": "default", "title": "   "}),
        json!({"board": "default"}),
        json!({"board": "default", "title": "a".repeat(201)}),
        json!({"title": "No board"}),
        json!({"board": "default", "title": "X", "status": "blocked"}),
    ];
    for body in cases {
        let reply = app.post("/tasks", body.clone()).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "body {body}");
    }
    let missing = app
        .post("/tasks", json!({"board": "nope", "title": "X"}))
        .await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    assert_eq!(app.get("/tasks").await.body, json!([]));
}

#[sqlx::test]
async fn a_title_of_exactly_200_characters_is_accepted(pool: PgPool) {
    let app = common::spawn(pool).await;
    let body = json!({"board": "default", "title": "a".repeat(200)});
    assert_eq!(app.post("/tasks", body).await.status, StatusCode::CREATED);
}

#[sqlx::test]
async fn moves_a_task_only_to_a_column_of_its_own_board(pool: PgPool) {
    let app = common::spawn(pool).await;
    app.board("s31", &["todo", "in_review"]).await;
    let key = app.task("s31", "Login").await;
    let moved = app
        .patch(&format!("/tasks/{key}"), json!({"status": "in_review"}))
        .await;
    assert_eq!(moved.status, StatusCode::OK);
    assert_eq!(moved.body["status_name"], "IN_REVIEW");
    // "done" is a column of the default board, not of s31.
    let foreign = app
        .patch(&format!("/tasks/{key}"), json!({"status": "done"}))
        .await;
    assert_eq!(foreign.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn updates_fields_and_unassigns_with_an_empty_name(pool: PgPool) {
    let app = common::spawn(pool).await;
    let key = app.task("default", "Login").await;
    let path = format!("/tasks/{key}");
    let before = app.get(&path).await.body;
    let updated = app
        .patch(
            &path,
            json!({"title": "  Login v2 ", "assignee": "Ala Nowak"}),
        )
        .await;
    assert_eq!(updated.body["title"], "Login v2");
    assert_eq!(updated.body["assignee"], "Ala Nowak");
    assert_ne!(updated.body["updated_at"], before["updated_at"]);
    let cleared = app.patch(&path, json!({"assignee": "  "})).await;
    assert_eq!(cleared.body["assignee"], serde_json::Value::Null);
    assert_eq!(cleared.body["title"], "Login v2");
    let blank = app.patch(&path, json!({"title": " "})).await;
    assert_eq!(blank.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn unknown_or_malformed_keys_are_not_found(pool: PgPool) {
    let app = common::spawn(pool).await;
    for key in ["TEM-999", "TEM-0", "TEM-x", "ABC-1"] {
        let reply = app.get(&format!("/tasks/{key}")).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "key {key}");
    }
}

#[sqlx::test]
async fn filters_by_board_and_status(pool: PgPool) {
    let app = common::spawn(pool).await;
    app.board("s31", &["todo", "qa"]).await;
    let on_s31 = app.task("s31", "A").await;
    app.task("default", "B").await;
    app.patch(&format!("/tasks/{on_s31}"), json!({"status": "qa"}))
        .await;
    let qa = app.get("/tasks?board=s31&status=qa").await;
    assert_eq!(qa.body.as_array().unwrap().len(), 1);
    assert_eq!(qa.body[0]["key"], on_s31);
    assert_eq!(
        app.get("/tasks?board=s31&status=todo").await.body,
        json!([])
    );
    assert_eq!(app.get("/tasks").await.body.as_array().unwrap().len(), 2);
    let no_board = app.get("/tasks?status=todo").await;
    assert_eq!(no_board.status, StatusCode::BAD_REQUEST);
    let bad_status = app.get("/tasks?board=s31&status=done").await;
    assert_eq!(bad_status.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn concurrent_creates_get_distinct_keys(pool: PgPool) {
    let app = common::spawn(pool).await;
    let handles: Vec<_> = (0..20)
        .map(|i| {
            let app = app.clone();
            tokio::spawn(async move { app.task("default", &format!("P{i}")).await })
        })
        .collect();
    let mut keys = HashSet::new();
    for handle in handles {
        keys.insert(handle.await.unwrap());
    }
    assert_eq!(keys.len(), 20);
}
