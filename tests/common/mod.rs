//! Shared harness of the API integration tests: each test gets a fresh, migrated database from
//! `#[sqlx::test]` (needs `DATABASE_URL` of a role that may create databases) and a Temgi server
//! on a random local port, signed in through [`fake_idp::FakeIdp`].

#![allow(dead_code)] // each test binary uses a different part of the harness

pub mod fake_directory;
pub mod fake_idp;
pub mod fake_speech;
pub mod huddle;
pub mod mcp;

use std::sync::Arc;

use reqwest::{Method, StatusCode};
use serde_json::Value;
use sqlx::PgPool;
use temgi::api::auth::{AuthState, CookieSettings};
use temgi::config_speech::SpeechOptions;
use temgi::domain::SystemClock;
use temgi::infra::memory::MemorySessions;
use temgi::infra::turn::ConfiguredIce;
use temgi::service::{AuthService, SessionPolicy};
use temgi::{ServerOptions, build_router};

pub const ORIGIN: &str = "http://localhost:3000";

/// A running server; requests go out as `user` (a demo user name, or `None` for anonymous).
#[derive(Clone)]
pub struct TestApp {
    pub base: String,
    http: reqwest::Client,
    user: Option<String>,
}

/// Status and parsed JSON body (`Value::Null` when the body is empty or not JSON).
pub struct Reply {
    pub status: StatusCode,
    pub body: Value,
    pub headers: reqwest::header::HeaderMap,
}

impl Reply {
    /// The body as text, for plain-text endpoints.
    pub fn text(&self) -> String {
        self.body.as_str().map(str::to_string).unwrap_or_default()
    }
}

pub async fn spawn(pool: PgPool) -> TestApp {
    spawn_with(pool, SpeechOptions::default()).await
}

/// A server with the given transcription engines.
pub async fn spawn_with(pool: PgPool, speech: SpeechOptions) -> TestApp {
    spawn_server(pool, speech, stun_only()).await
}

/// A server handing out the given ICE configuration (TURN tests).
pub async fn spawn_with_ice(pool: PgPool, ice: ConfiguredIce) -> TestApp {
    spawn_server(pool, SpeechOptions::default(), ice).await
}

pub fn stun_only() -> ConfiguredIce {
    ConfiguredIce {
        stun: vec!["stun:stun.example:3478".into()],
        turn: None,
    }
}

async fn spawn_server(pool: PgPool, speech: SpeechOptions, ice: ConfiguredIce) -> TestApp {
    let server = ServerOptions {
        mcp_allowed_hosts: vec!["localhost".into(), "127.0.0.1".into()],
        web_dir: "web".into(),
        ice: Arc::new(ice),
        speech,
        directory: Some(Arc::new(fake_directory::FakeDirectory)),
    };
    let app = build_router(pool, server, auth_state()).unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    TestApp {
        base: format!("http://{addr}"),
        http: reqwest::Client::builder().no_proxy().build().unwrap(),
        user: Some("ala".into()),
    }
}

fn auth_state() -> AuthState {
    let idp = Arc::new(fake_idp::FakeIdp);
    AuthState {
        service: AuthService::new(
            idp.clone(),
            idp,
            Arc::new(MemorySessions::new()),
            Arc::new(SystemClock),
            SessionPolicy::default(),
        ),
        cookies: CookieSettings { secure: false },
        app_origin: ORIGIN.into(),
        issuer: "http://idp.invalid/realms/temgi".into(),
    }
}

impl TestApp {
    /// The same server, with requests sent as another user (`None`: no credentials).
    pub fn as_user(&self, user: Option<&str>) -> TestApp {
        TestApp {
            base: self.base.clone(),
            http: self.http.clone(),
            user: user.map(str::to_string),
        }
    }

    pub fn request(&self, method: Method, path: &str) -> reqwest::RequestBuilder {
        let req = self.http.request(method, format!("{}{path}", self.base));
        match &self.user {
            Some(user) => req.bearer_auth(user),
            None => req,
        }
    }

    pub async fn send(&self, req: reqwest::RequestBuilder) -> Reply {
        let res = req.send().await.expect("request failed");
        let status = res.status();
        let headers = res.headers().clone();
        let text = res.text().await.unwrap_or_default();
        let body = serde_json::from_str(&text).unwrap_or(if text.is_empty() {
            Value::Null
        } else {
            Value::String(text)
        });
        Reply {
            status,
            body,
            headers,
        }
    }

    pub async fn get(&self, path: &str) -> Reply {
        self.send(self.request(Method::GET, path)).await
    }

    pub async fn delete(&self, path: &str) -> Reply {
        self.send(self.request(Method::DELETE, path)).await
    }

    pub async fn post(&self, path: &str, body: Value) -> Reply {
        self.send(self.request(Method::POST, path).json(&body))
            .await
    }

    pub async fn patch(&self, path: &str, body: Value) -> Reply {
        self.send(self.request(Method::PATCH, path).json(&body))
            .await
    }

    pub async fn put(&self, path: &str, body: Value) -> Reply {
        self.send(self.request(Method::PUT, path).json(&body)).await
    }

    /// Creates a board with the given column keys (column names are the keys upper-cased).
    pub async fn board(&self, slug: &str, columns: &[&str]) -> Reply {
        let columns: Vec<Value> = columns
            .iter()
            .map(|k| serde_json::json!({"key": k, "name": k.to_uppercase()}))
            .collect();
        let reply = self
            .post(
                "/boards",
                serde_json::json!({"slug": slug, "name": slug, "columns": columns}),
            )
            .await;
        assert_eq!(
            reply.status,
            StatusCode::CREATED,
            "board {slug}: {}",
            reply.body
        );
        reply
    }

    /// Creates a task and returns its key.
    pub async fn task(&self, board: &str, title: &str) -> String {
        let reply = self
            .post(
                "/tasks",
                serde_json::json!({"board": board, "title": title}),
            )
            .await;
        assert_eq!(reply.status, StatusCode::CREATED, "task: {}", reply.body);
        reply.body["key"].as_str().unwrap().to_string()
    }

    /// Posts a chat message (creating the channel first if needed) and returns its id.
    pub async fn message(&self, channel: &str, body: &str, parent: Option<&str>) -> String {
        self.post("/channels", serde_json::json!({"name": channel}))
            .await;
        let reply = self
            .post(
                &format!("/channels/{channel}/messages"),
                serde_json::json!({"body": body, "parent_id": parent}),
            )
            .await;
        assert_eq!(reply.status, StatusCode::CREATED, "message: {}", reply.body);
        reply.body["id"].as_str().unwrap().to_string()
    }
}
