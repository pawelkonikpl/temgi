//! Sprints on boards (`.github/task/sprints.md`, S1-S16 and S28).

mod common;

use common::TestApp;
use reqwest::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

fn sprint(name: &str, start: &str, end: &str) -> Value {
    json!({"name": name, "start_date": start, "end_date": end})
}

async fn create_sprint(app: &TestApp, board: &str, body: Value) -> String {
    let reply = app.post(&format!("/boards/{board}/sprints"), body).await;
    assert_eq!(reply.status, StatusCode::CREATED, "sprint: {}", reply.body);
    reply.body["id"].as_str().unwrap().to_string()
}

#[sqlx::test]
async fn a_new_sprint_is_planned(pool: PgPool) {
    let app = common::spawn(pool).await;
    let reply = app
        .post(
            "/boards/default/sprints",
            sprint("Sprint 31", "2026-12-09", "2026-12-20"),
        )
        .await;
    assert_eq!(reply.status, StatusCode::CREATED);
    assert_eq!(reply.body["state"], "planned");
    let one_day = sprint("One day", "2027-01-04", "2027-01-04");
    assert_eq!(
        app.post("/boards/default/sprints", one_day).await.status,
        StatusCode::CREATED
    );
}

#[sqlx::test]
async fn rejects_invalid_sprints(pool: PgPool) {
    let app = common::spawn(pool).await;
    let mut bad_state = sprint("x", "2026-12-09", "2026-12-09");
    bad_state["state"] = json!("done");
    let cases = [
        sprint("  ", "2026-12-09", "2026-12-20"),
        sprint(&"a".repeat(101), "2026-12-09", "2026-12-20"),
        sprint("x", "2026-12-20", "2026-12-09"),
        sprint("x", "2026-13-01", "2026-12-09"),
        bad_state,
    ];
    for body in cases {
        let reply = app.post("/boards/default/sprints", body.clone()).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "body {body}");
    }
    assert_eq!(app.get("/boards/default/sprints").await.body, json!([]));
    let missing = app
        .post(
            "/boards/nope/sprints",
            sprint("x", "2026-12-09", "2026-12-09"),
        )
        .await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn a_board_has_at_most_one_active_sprint(pool: PgPool) {
    let app = common::spawn(pool).await;
    app.board("other", &["todo"]).await;
    let s31 = create_sprint(&app, "default", sprint("S31", "2026-12-09", "2026-12-20")).await;
    let s32 = create_sprint(&app, "default", sprint("S32", "2027-01-04", "2027-01-15")).await;
    let started = app
        .patch(&format!("/sprints/{s31}"), json!({"state": "active"}))
        .await;
    assert_eq!(started.status, StatusCode::OK);
    let second = app
        .patch(&format!("/sprints/{s32}"), json!({"state": "active"}))
        .await;
    assert_eq!(second.status, StatusCode::CONFLICT);
    assert_eq!(
        app.get(&format!("/sprints/{s32}")).await.body["state"],
        "planned"
    );
    let mut elsewhere = sprint("Z1", "2026-12-09", "2026-12-20");
    elsewhere["state"] = json!("active");
    create_sprint(&app, "other", elsewhere).await;
}

#[sqlx::test]
async fn assigns_tasks_only_to_open_sprints_of_their_own_board(pool: PgPool) {
    let app = common::spawn(pool).await;
    app.board("other", &["todo"]).await;
    let own = create_sprint(&app, "default", sprint("S31", "2026-12-09", "2026-12-20")).await;
    let foreign = create_sprint(&app, "other", sprint("Z1", "2026-12-09", "2026-12-20")).await;
    let mut closed = sprint("Old", "2026-11-01", "2026-11-14");
    closed["state"] = json!("closed");
    let closed = create_sprint(&app, "default", closed).await;
    let key = app.task("default", "One").await;
    let path = format!("/tasks/{key}");
    let assigned = app.patch(&path, json!({"sprint": own})).await;
    assert_eq!(assigned.status, StatusCode::OK);
    assert_eq!(assigned.body["sprint"], own.as_str());
    let zero = "00000000-0000-0000-0000-000000000000";
    let cases = [
        (foreign.as_str(), StatusCode::BAD_REQUEST),
        (zero, StatusCode::NOT_FOUND),
        ("abc", StatusCode::BAD_REQUEST),
        (closed.as_str(), StatusCode::BAD_REQUEST),
    ];
    for (id, status) in cases {
        let reply = app.patch(&path, json!({"sprint": id})).await;
        assert_eq!(reply.status, status, "sprint {id}");
    }
    let removed = app.patch(&path, json!({"sprint": ""})).await;
    assert_eq!(removed.body["sprint"], Value::Null);
}

#[sqlx::test]
async fn lists_a_sprints_tasks_only_within_its_board(pool: PgPool) {
    let app = common::spawn(pool).await;
    app.board("other", &["todo"]).await;
    let s31 = create_sprint(&app, "default", sprint("S31", "2026-12-09", "2026-12-20")).await;
    let s32 = create_sprint(&app, "default", sprint("S32", "2027-01-04", "2027-01-15")).await;
    let created = app
        .post(
            "/tasks",
            json!({"board": "default", "title": "In", "sprint": s31}),
        )
        .await;
    assert_eq!(created.status, StatusCode::CREATED);
    app.task("default", "Out").await;
    let listed = app.get(&format!("/tasks?board=default&sprint={s31}")).await;
    assert_eq!(listed.body.as_array().unwrap().len(), 1);
    assert_eq!(listed.body[0]["title"], "In");
    let empty = app.get(&format!("/tasks?board=default&sprint={s32}")).await;
    assert_eq!(empty.body, json!([]));
    for query in [format!("sprint={s31}"), format!("board=other&sprint={s31}")] {
        let reply = app.get(&format!("/tasks?{query}")).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST, "query {query}");
    }
}

#[sqlx::test]
async fn completion_follows_the_last_column_not_its_name(pool: PgPool) {
    let app = common::spawn(pool).await;
    let s31 = create_sprint(&app, "default", sprint("S31", "2026-12-09", "2026-12-20")).await;
    for (title, status) in [("A", "todo"), ("B", "in_progress"), ("C", "done")] {
        let body = json!({"board": "default", "title": title, "sprint": s31, "status": status});
        app.post("/tasks", body).await;
    }
    let before = app.get(&format!("/sprints/{s31}")).await.body;
    assert_eq!(
        (
            before["task_count"].clone(),
            before["completed_count"].clone()
        ),
        (json!(3), json!(1))
    );
    let columns = json!([{"key": "todo", "name": "To Do"}, {"key": "in_progress", "name": "Doing"},
        {"key": "done", "name": "Done"}, {"key": "shipped", "name": "Shipped"}]);
    app.put("/boards/default/columns", columns).await;
    let after = app.get(&format!("/sprints/{s31}")).await.body;
    assert_eq!(after["completed_count"], 0);
}

#[sqlx::test]
async fn sprints_are_ordered_active_then_planned_then_closed(pool: PgPool) {
    let app = common::spawn(pool).await;
    app.board("other", &["todo"]).await;
    let with_state = |name: &str, start: &str, end: &str, state: &str| {
        let mut body = sprint(name, start, end);
        body["state"] = json!(state);
        body
    };
    let bodies = [
        with_state("Closed old", "2026-10-01", "2026-10-14", "closed"),
        with_state("Planned late", "2027-02-01", "2027-02-14", "planned"),
        with_state("Closed recent", "2026-11-01", "2026-11-14", "closed"),
        with_state("Active", "2026-12-09", "2026-12-20", "active"),
        with_state("Planned soon", "2027-01-04", "2027-01-15", "planned"),
    ];
    for body in bodies {
        create_sprint(&app, "default", body).await;
    }
    create_sprint(&app, "other", sprint("Z1", "2026-12-09", "2026-12-20")).await;
    let names: Vec<String> = app
        .get("/boards/default/sprints")
        .await
        .body
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        names,
        [
            "Active",
            "Planned soon",
            "Planned late",
            "Closed recent",
            "Closed old"
        ]
    );
    let all = app.get("/sprints").await;
    assert_eq!(all.status, StatusCode::OK);
    let text = all.body.to_string();
    assert!(
        text.contains("Planned soon") && text.contains("Z1"),
        "all sprints: {text}"
    );
}
