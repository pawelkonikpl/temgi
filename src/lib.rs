//! Temgi prototype: tasks + team chat, exposed over REST and MCP.

pub mod api;
pub mod config;
pub mod domain;
pub mod infra;
pub mod service;

use std::sync::Arc;

use axum::Router;
use sqlx::PgPool;
use tower_http::services::ServeDir;

use crate::infra::postgres::{PgBoardRepo, PgChatRepo, PgTaskRepo};
use crate::service::Services;

/// Wires repositories, services, both API layers and the static web UI into one router.
pub fn build_app(pool: PgPool, mcp_allowed_hosts: Vec<String>, web_dir: &str) -> Router {
    let services = Services::new(
        Arc::new(PgTaskRepo::new(pool.clone())),
        Arc::new(PgChatRepo::new(pool.clone())),
        Arc::new(PgBoardRepo::new(pool)),
    );
    api::rest::router(services.clone())
        .nest_service("/mcp", api::mcp::service(services, mcp_allowed_hosts))
        .fallback_service(ServeDir::new(web_dir))
}
