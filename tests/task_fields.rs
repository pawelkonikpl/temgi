//! Priority and labels on tasks (`.github/task/task-fields.md`, P1-P17).

mod common;

use common::mcp::McpClient;
use reqwest::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

fn keys(reply: &Value) -> Vec<String> {
    reply
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["key"].as_str().unwrap().to_string())
        .collect()
}

#[sqlx::test]
async fn a_new_task_defaults_to_medium_without_labels(pool: PgPool) {
    let app = common::spawn(pool).await;
    let reply = app
        .post("/tasks", json!({"board": "default", "title": "X"}))
        .await;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.body["priority"], "medium");
    assert_eq!(reply.body["labels"], json!([]));
}

#[sqlx::test]
async fn priority_and_labels_are_stored_normalized(pool: PgPool) {
    let app = common::spawn(pool).await;
    let body = json!({"board": "default", "title": "X", "priority": "urgent",
        "labels": ["Bug", " frontend ", "bug "]});
    let reply = app.post("/tasks", body).await;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.body["priority"], "urgent");
    assert_eq!(reply.body["labels"], json!(["bug", "frontend"]));
    let key = reply.body["key"].as_str().unwrap();
    let stored = app.get(&format!("/tasks/{key}")).await;
    assert_eq!(stored.body["labels"], json!(["bug", "frontend"]));
}

#[sqlx::test]
async fn rejects_bad_priorities_and_labels(pool: PgPool) {
    let app = common::spawn(pool).await;
    let bad_labels = ["", "-x", "ui/ux", &"a".repeat(31), "zażółć"];
    let mut cases: Vec<Value> = ["critical", "High", ""]
        .iter()
        .map(|p| json!({"board": "default", "title": "X", "priority": p}))
        .collect();
    cases.push(json!({"board": "default", "title": "X", "priority": null}));
    cases.push(json!({"board": "default", "title": "X", "labels": null}));
    for label in bad_labels {
        cases.push(json!({"board": "default", "title": "X", "labels": ["ok", label]}));
    }
    for body in cases {
        let reply = app.post("/tasks", body.clone()).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "body {body}");
    }
    assert_eq!(app.get("/tasks").await.body, json!([]));
    let named = app
        .post(
            "/tasks",
            json!({"board": "default", "title": "X", "labels": ["ui/ux"]}),
        )
        .await;
    assert!(
        named.body.to_string().contains("ui/ux"),
        "error names the label"
    );
}

#[sqlx::test]
async fn the_label_limit_counts_after_merging_duplicates(pool: PgPool) {
    let app = common::spawn(pool).await;
    let ten: Vec<String> = (0..10).map(|i| format!("l{i}")).collect();
    let mut eleven_with_duplicate = ten.clone();
    eleven_with_duplicate.push("L0".into());
    let mut eleven = ten.clone();
    eleven.push("l10".into());
    let post = |labels: Vec<String>| {
        app.post(
            "/tasks",
            json!({"board": "default", "title": "X", "labels": labels}),
        )
    };
    assert_eq!(post(ten).await.status, StatusCode::CREATED);
    let merged = post(eleven_with_duplicate).await;
    assert_eq!(merged.status, StatusCode::CREATED);
    assert_eq!(merged.body["labels"].as_array().unwrap().len(), 10);
    assert_eq!(post(eleven).await.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn patch_changes_only_the_fields_it_names(pool: PgPool) {
    let app = common::spawn(pool).await;
    let body = json!({"board": "default", "title": "X", "priority": "high", "labels": ["bug"]});
    let created = app.post("/tasks", body).await.body;
    let path = format!("/tasks/{}", created["key"].as_str().unwrap());
    let renamed = app.patch(&path, json!({"title": "Y"})).await.body;
    assert_eq!(
        (renamed["priority"].clone(), renamed["labels"].clone()),
        (json!("high"), json!(["bug"]))
    );
    let lowered = app.patch(&path, json!({"priority": "low"})).await.body;
    assert_eq!(lowered["priority"], "low");
    assert_ne!(lowered["updated_at"], renamed["updated_at"]);
    let relabeled = app
        .patch(&path, json!({"labels": ["UI", "ui", "api"]}))
        .await
        .body;
    assert_eq!(relabeled["labels"], json!(["ui", "api"]));
    let cleared = app.patch(&path, json!({"labels": []})).await.body;
    assert_eq!(cleared["labels"], json!([]));
    for bad in [
        json!({"priority": null}),
        json!({"priority": "critical"}),
        json!({"labels": null}),
        json!({"labels": ["-x"]}),
    ] {
        assert_eq!(
            app.patch(&path, bad.clone()).await.status,
            StatusCode::BAD_REQUEST,
            "{bad}"
        );
    }
    assert_eq!(
        app.get(&path).await.body["priority"],
        "low",
        "rejected patches change nothing"
    );
}

#[sqlx::test]
async fn filters_by_exact_label_and_priority(pool: PgPool) {
    let app = common::spawn(pool).await;
    app.board("other", &["todo"]).await;
    let mut make = Vec::new();
    for (board, priority, labels) in [
        ("default", "high", vec!["bug"]),
        ("default", "high", vec!["bugfix"]),
        ("default", "low", vec![]),
        ("other", "high", vec!["bug"]),
    ] {
        let body = json!({"board": board, "title": "T", "priority": priority, "labels": labels});
        make.push(
            app.post("/tasks", body).await.body["key"]
                .as_str()
                .unwrap()
                .to_string(),
        );
    }
    let bug = keys(&app.get("/tasks?label=bug").await.body);
    assert_eq!(bug, [make[0].clone(), make[3].clone()]);
    assert_eq!(keys(&app.get("/tasks?label=BUG").await.body), bug);
    let high_default = keys(&app.get("/tasks?priority=high&board=default").await.body);
    assert_eq!(high_default, [make[0].clone(), make[1].clone()]);
    for query in ["priority=critical", "label=-x", "priority=High"] {
        let reply = app.get(&format!("/tasks?{query}")).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "{query}");
    }
}

#[sqlx::test]
async fn existing_tasks_get_medium_and_no_labels_after_the_migration(pool: PgPool) {
    // A row written the way code before 0006 wrote it: without the new columns.
    let app = common::spawn(pool.clone()).await;
    sqlx::query(
        "INSERT INTO tasks (id, title, description, board_id, column_id) \
         SELECT gen_random_uuid(), 'Old', '', b.id, c.id FROM boards b \
         JOIN board_columns c ON c.board_id = b.id WHERE b.slug = 'default' AND c.key = 'todo'",
    )
    .execute(&pool)
    .await
    .unwrap();
    let old = app.get("/tasks").await.body;
    assert_eq!(
        (old[0]["priority"].clone(), old[0]["labels"].clone()),
        (json!("medium"), json!([]))
    );
}

#[sqlx::test]
async fn mcp_filters_by_label_and_shows_the_fields(pool: PgPool) {
    let app = common::spawn(pool).await;
    let body = json!({"board": "default", "title": "Crash", "priority": "urgent", "labels": ["bug", "ios"]});
    let key = app.post("/tasks", body).await.body["key"]
        .as_str()
        .unwrap()
        .to_string();
    app.task("default", "Plain").await;
    let mut mcp = McpClient::connect(&app).await;
    let (err, list) = mcp.tool("list_tasks", json!({"label": "bug"})).await;
    assert!(!err, "{list}");
    assert!(list.contains("Crash") && !list.contains("Plain"), "{list}");
    assert!(list.contains("· Urgent #bug #ios"), "{list}");
    let (err, _) = mcp
        .tool("list_tasks", json!({"priority": "critical"}))
        .await;
    assert!(err);
    let (_, md) = mcp.tool("get_task_context", json!({"task_key": key})).await;
    assert!(
        md.contains("- Priority: Urgent") && md.contains("- Labels: bug, ios"),
        "{md}"
    );
}
