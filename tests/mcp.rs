//! The MCP tools over streamable HTTP (`.github/task/mcp-prototype.md` 16-18, `sprints.md` S24).

mod common;

use common::mcp::McpClient;
use reqwest::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

#[sqlx::test]
async fn lists_every_tool(pool: PgPool) {
    let app = common::spawn(pool).await;
    let mut mcp = McpClient::connect(&app).await;
    let result = mcp.rpc("tools/list", json!({})).await;
    let mut names: Vec<&str> = result["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    let expected = [
        "get_task_context",
        "get_transcript",
        "list_boards",
        "list_sprints",
        "list_tasks",
        "list_transcripts",
        "pin_thread",
        "pin_transcript",
        "post_message",
    ];
    assert_eq!(names, expected);
}

#[sqlx::test]
async fn posts_pins_and_reads_the_context_as_markdown(pool: PgPool) {
    let app = common::spawn(pool).await;
    let key = app.task("default", "Login").await;
    app.post("/channels", json!({"name": "backend"})).await;
    let mut mcp = McpClient::connect(&app).await;
    let (err, posted) = mcp
        .tool(
            "post_message",
            json!({"channel": "backend", "body": "Session timeout 30 min"}),
        )
        .await;
    assert!(!err, "post_message: {posted}");
    let messages = app.get("/channels/backend/messages").await.body;
    assert_eq!(
        messages[0]["author"], "Ala Nowak",
        "posted as the token's user"
    );
    let id = messages[0]["id"].as_str().unwrap();
    let (err, pinned) = mcp
        .tool("pin_thread", json!({"task_key": key, "message_id": id}))
        .await;
    assert!(!err, "pin_thread: {pinned}");
    let (err, md) = mcp.tool("get_task_context", json!({"task_key": key})).await;
    assert!(!err);
    assert!(md.starts_with(&format!("# {key} Login")), "markdown: {md}");
    assert!(md.contains("Session timeout 30 min"), "markdown: {md}");
}

#[sqlx::test]
async fn tool_errors_are_reported_not_thrown(pool: PgPool) {
    let app = common::spawn(pool).await;
    let mut mcp = McpClient::connect(&app).await;
    let (err, text) = mcp
        .tool("get_task_context", json!({"task_key": "TEM-999"}))
        .await;
    assert!(err, "missing task: {text}");
    let (err, text) = mcp.tool("list_tasks", json!({"status": "todo"})).await;
    assert!(err, "status without board: {text}");
}

#[sqlx::test]
async fn lists_boards_sprints_and_a_sprints_tasks(pool: PgPool) {
    let app = common::spawn(pool).await;
    let body = json!({"name": "Sprint 31", "start_date": "2026-12-09", "end_date": "2026-12-20"});
    let sprint = app.post("/boards/default/sprints", body).await.body["id"].clone();
    app.post(
        "/tasks",
        json!({"board": "default", "title": "In sprint", "sprint": sprint}),
    )
    .await;
    app.task("default", "Elsewhere").await;
    let mut mcp = McpClient::connect(&app).await;
    let (_, boards) = mcp.tool("list_boards", json!({})).await;
    assert!(boards.contains("default"), "boards: {boards}");
    let (_, sprints) = mcp.tool("list_sprints", json!({"board": "default"})).await;
    assert!(sprints.contains("Sprint 31"), "sprints: {sprints}");
    let args = json!({"board": "default", "sprint": sprint});
    let (_, tasks) = mcp.tool("list_tasks", args).await;
    assert!(
        tasks.contains("In sprint") && !tasks.contains("Elsewhere"),
        "tasks: {tasks}"
    );
}

#[sqlx::test]
async fn mcp_without_a_token_points_at_the_resource_metadata(pool: PgPool) {
    let app = common::spawn(pool).await.as_user(None);
    let reply = app.post("/mcp", Value::Object(Default::default())).await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    let challenge = reply.headers["www-authenticate"].to_str().unwrap();
    assert!(
        challenge.contains("/.well-known/oauth-protected-resource"),
        "{challenge}"
    );
}
