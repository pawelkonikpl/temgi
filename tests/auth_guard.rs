//! The guard in front of protected routes (`.github/task/keycloak-login.md`, A8-A10, A16).
//! Cookie sessions and the browser login need Keycloak; the Playwright suite covers them.

mod common;

use reqwest::{Method, StatusCode};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test]
async fn health_and_metadata_need_no_login(pool: PgPool) {
    let app = common::spawn(pool).await.as_user(None);
    let health = app.get("/health").await;
    assert_eq!(health.status, StatusCode::OK);
    assert_eq!(health.text(), "ok");
    let metadata = app.get("/.well-known/oauth-protected-resource").await;
    assert_eq!(metadata.status, StatusCode::OK);
}

#[sqlx::test]
async fn protected_routes_refuse_anonymous_requests(pool: PgPool) {
    let app = common::spawn(pool).await.as_user(None);
    for path in [
        "/boards",
        "/tasks",
        "/channels",
        "/sprints",
        "/presence",
        "/auth/me",
    ] {
        let reply = app.get(path).await;
        assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "path {path}");
    }
    let challenge = app.get("/boards").await.headers["www-authenticate"].clone();
    assert!(
        challenge
            .to_str()
            .unwrap()
            .starts_with("Bearer resource_metadata=")
    );
}

#[sqlx::test]
async fn an_unknown_bearer_token_is_refused(pool: PgPool) {
    let app = common::spawn(pool).await.as_user(Some("mallory"));
    assert_eq!(app.get("/boards").await.status, StatusCode::UNAUTHORIZED);
    let reply = app.post("/channels", json!({"name": "x"})).await;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn a_bearer_token_needs_no_csrf_header(pool: PgPool) {
    let app = common::spawn(pool).await;
    let reply = app.post("/channels", json!({"name": "general"})).await;
    assert_eq!(reply.status, StatusCode::CREATED);
}

#[sqlx::test]
async fn a_forged_session_cookie_is_refused(pool: PgPool) {
    let app = common::spawn(pool).await.as_user(None);
    let req = app
        .request(Method::GET, "/boards")
        .header("cookie", "temgi-session=forged");
    assert_eq!(app.send(req).await.status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn call_config_hands_out_the_configured_ice_servers(pool: PgPool) {
    let app = common::spawn(pool).await;
    let reply = app.get("/call-config").await;
    assert_eq!(reply.status, StatusCode::OK);
    assert!(
        reply.body.to_string().contains("stun:stun.example:3478"),
        "{}",
        reply.body
    );
}
