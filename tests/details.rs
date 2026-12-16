//! Acceptance criteria and comments on a task (`.github/task/ticket-detail.md`, D1-D8).

mod common;

use reqwest::StatusCode;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn criteria_are_listed_in_creation_order_and_can_be_ticked(pool: PgPool) {
    let app = common::spawn(pool).await;
    let key = app.task("default", "Quantize").await;
    let path = format!("/tasks/{key}/criteria");
    let first = app.post(&path, json!({"text": "Quantize to int8"})).await;
    assert_eq!(first.status, StatusCode::CREATED);
    assert_eq!(first.body["done"], false);
    app.post(&path, json!({"text": "Recall delta within 0.4%"}))
        .await;
    let listed = app.get(&path).await;
    let texts: Vec<&str> = listed
        .body
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["text"].as_str().unwrap())
        .collect();
    assert_eq!(texts, ["Quantize to int8", "Recall delta within 0.4%"]);
    let id = first.body["id"].as_str().unwrap();
    let ticked = app
        .patch(&format!("{path}/{id}"), json!({"done": true}))
        .await;
    assert_eq!(ticked.status, StatusCode::OK);
    assert_eq!(ticked.body["done"], true);
    let deleted = app.delete(&format!("{path}/{id}")).await;
    assert!(deleted.status.is_success(), "delete: {}", deleted.status);
    assert_eq!(app.get(&path).await.body.as_array().unwrap().len(), 1);
}

#[sqlx::test]
async fn rejects_blank_or_too_long_criteria(pool: PgPool) {
    let app = common::spawn(pool).await;
    let key = app.task("default", "X").await;
    let path = format!("/tasks/{key}/criteria");
    for text in ["  ".to_string(), "a".repeat(301)] {
        let reply = app.post(&path, json!({"text": text})).await;
        assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    }
    let max = app.post(&path, json!({"text": "a".repeat(300)})).await;
    assert_eq!(max.status, StatusCode::CREATED);
}

#[sqlx::test]
async fn a_task_holds_at_most_fifty_criteria(pool: PgPool) {
    let app = common::spawn(pool).await;
    let key = app.task("default", "X").await;
    let path = format!("/tasks/{key}/criteria");
    for i in 0..50 {
        let reply = app.post(&path, json!({"text": format!("c{i}")})).await;
        assert_eq!(reply.status, StatusCode::CREATED, "criterion {i}");
    }
    let over = app.post(&path, json!({"text": "fifty-one"})).await;
    assert_eq!(over.status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn a_criterion_is_reachable_only_through_its_own_task(pool: PgPool) {
    let app = common::spawn(pool).await;
    let owner = app.task("default", "Owner").await;
    let other = app.task("default", "Other").await;
    let created = app
        .post(&format!("/tasks/{owner}/criteria"), json!({"text": "x"}))
        .await;
    let id = created.body["id"].as_str().unwrap();
    let foreign = app
        .patch(
            &format!("/tasks/{other}/criteria/{id}"),
            json!({"done": true}),
        )
        .await;
    assert_eq!(foreign.status, StatusCode::NOT_FOUND);
    let zero = "00000000-0000-0000-0000-000000000000";
    let missing = app.delete(&format!("/tasks/{owner}/criteria/{zero}")).await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    let no_task = app
        .post("/tasks/TEM-999/criteria", json!({"text": "x"}))
        .await;
    assert_eq!(no_task.status, StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn comments_are_signed_by_the_user_and_listed_oldest_first(pool: PgPool) {
    let app = common::spawn(pool).await;
    let key = app.task("default", "X").await;
    let path = format!("/tasks/{key}/comments");
    let first = app
        .post(&path, json!({"author": "  ", "body": "P99 dropped"}))
        .await;
    assert_eq!(first.status, StatusCode::CREATED);
    assert_eq!(first.body["author"], "Ala Nowak");
    app.as_user(Some("celina"))
        .post(&path, json!({"body": "Soak test next"}))
        .await;
    let listed = app.get(&path).await;
    let authors: Vec<&str> = listed
        .body
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["author"].as_str().unwrap())
        .collect();
    assert_eq!(authors, ["Ala Nowak", "Celina Kowalska"]);
    let blank = app.post(&path, json!({"body": "  "})).await;
    assert_eq!(blank.status, StatusCode::BAD_REQUEST);
    let no_task = app
        .post("/tasks/TEM-999/comments", json!({"body": "b"}))
        .await;
    assert_eq!(no_task.status, StatusCode::NOT_FOUND);
}
