//! Boards and their columns (`.github/task/board-ui.md`, criteria B1-B14).

mod common;

use reqwest::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

fn columns(n: usize, name: &str) -> Value {
    (0..n)
        .map(|i| json!({"key": format!("c{i}"), "name": name}))
        .collect()
}

#[sqlx::test]
async fn migration_seeds_the_default_board(pool: PgPool) {
    let app = common::spawn(pool).await;
    let reply = app.get("/boards").await;
    assert_eq!(reply.status, StatusCode::OK);
    let default = &reply.body[0];
    assert_eq!(default["slug"], "default");
    let keys: Vec<&str> = default["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, ["todo", "in_progress", "done"]);
}

#[sqlx::test]
async fn creates_a_board_and_refuses_a_duplicate_slug(pool: PgPool) {
    let app = common::spawn(pool).await;
    let body = json!({"slug": "sprint-31", "name": "Sprint 31",
        "columns": [{"key": "todo", "name": "To Do"}, {"key": "in_review", "name": "In Review"}]});
    let created = app.post("/boards", body.clone()).await;
    assert_eq!(created.status, StatusCode::CREATED);
    assert_eq!(created.body["columns"][1]["name"], "In Review");
    assert_eq!(app.post("/boards", body).await.status, StatusCode::CONFLICT);
}

#[sqlx::test]
async fn rejects_invalid_columns(pool: PgPool) {
    let app = common::spawn(pool).await;
    let cases = [
        json!([]),
        json!([{"key": "a", "name": "A"}, {"key": "a", "name": "B"}]),
        json!([{"key": "In Review", "name": "A"}]),
        json!([{"key": "a", "name": "  "}]),
        columns(21, "x"),
    ];
    for cols in cases {
        let reply = app
            .post(
                "/boards",
                json!({"slug": "b4", "name": "x", "columns": cols}),
            )
            .await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "columns {cols}");
    }
    assert_eq!(app.get("/boards/b4").await.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn accepts_twenty_columns_with_fifty_character_names(pool: PgPool) {
    let app = common::spawn(pool).await;
    let body = json!({"slug": "b20", "name": "x", "columns": columns(20, &"x".repeat(50))});
    assert_eq!(app.post("/boards", body).await.status, StatusCode::CREATED);
}

#[sqlx::test]
async fn refuses_a_link_to_a_missing_channel(pool: PgPool) {
    let app = common::spawn(pool).await;
    let body = json!({"slug": "b6", "name": "x", "channel": "nope",
        "columns": [{"key": "a", "name": "A"}]});
    assert_eq!(
        app.post("/boards", body).await.status,
        StatusCode::NOT_FOUND
    );
}

#[sqlx::test]
async fn links_and_unlinks_a_channel(pool: PgPool) {
    let app = common::spawn(pool).await;
    app.post("/channels", json!({"name": "backend"})).await;
    let linked = app
        .patch("/boards/default", json!({"channel": "backend"}))
        .await;
    assert_eq!(linked.status, StatusCode::OK);
    assert_eq!(linked.body["channel"], "backend");
    let unlinked = app.patch("/boards/default", json!({"channel": ""})).await;
    assert_eq!(unlinked.body["channel"], Value::Null);
}

#[sqlx::test]
async fn replacing_columns_keeps_tasks_in_renamed_and_reordered_columns(pool: PgPool) {
    let app = common::spawn(pool).await;
    app.board("s31", &["todo", "in_review"]).await;
    let key = app.task("s31", "Login").await;
    let new =
        json!([{"key": "in_review", "name": "In Review"}, {"key": "todo", "name": "Backlog"}]);
    let reply = app.put("/boards/s31/columns", new).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(reply.body["columns"][0]["key"], "in_review");
    let task = app.get(&format!("/tasks/{key}")).await;
    assert_eq!(task.body["status"], "todo");
    assert_eq!(task.body["status_name"], "Backlog");
}

#[sqlx::test]
async fn a_column_with_tasks_cannot_be_removed(pool: PgPool) {
    let app = common::spawn(pool).await;
    app.board("s31", &["todo", "in_review"]).await;
    let key = app.task("s31", "Login").await;
    app.patch(&format!("/tasks/{key}"), json!({"status": "in_review"}))
        .await;
    let reply = app
        .put(
            "/boards/s31/columns",
            json!([{"key": "todo", "name": "Backlog"}]),
        )
        .await;
    assert_eq!(reply.status, StatusCode::CONFLICT);
    let empty = app
        .put(
            "/boards/s31/columns",
            json!([{"key": "in_review", "name": "Review"}]),
        )
        .await;
    assert_eq!(
        empty.status,
        StatusCode::OK,
        "the empty column 'todo' may go"
    );
}

#[sqlx::test]
async fn adding_a_column_keeps_existing_ones(pool: PgPool) {
    let app = common::spawn(pool).await;
    app.board("b20", &["c0", "c1"]).await;
    let reply = app
        .put(
            "/boards/b20/columns",
            json!([{"key": "c0", "name": "x"}, {"key": "qa", "name": "QA"}]),
        )
        .await;
    assert_eq!(reply.status, StatusCode::OK);
    let tasks = app.get("/tasks?board=b20&status=qa").await;
    assert_eq!(tasks.status, StatusCode::OK);
    assert_eq!(tasks.body, json!([]));
}
