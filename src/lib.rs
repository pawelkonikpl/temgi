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

use crate::infra::memory::{MemoryCallRooms, MemoryPresence};
use crate::infra::postgres::{
    PgBoardRepo, PgChatRepo, PgSprintRepo, PgTaskDetailsRepo, PgTaskRepo,
};
use crate::service::{LiveRegistries, Services};

/// Everything `build_app` needs besides the database pool.
pub struct AppOptions {
    pub mcp_allowed_hosts: Vec<String>,
    pub web_dir: String,
    /// STUN/TURN URLs handed to browsers for calls.
    pub ice_servers: Vec<String>,
}

/// Wires repositories, services, both API layers and the static web UI into one router.
pub fn build_app(pool: PgPool, options: AppOptions) -> Router {
    let services = Services::new(
        Arc::new(PgTaskRepo::new(pool.clone())),
        Arc::new(PgChatRepo::new(pool.clone())),
        Arc::new(PgBoardRepo::new(pool.clone())),
        Arc::new(PgTaskDetailsRepo::new(pool.clone())),
        Arc::new(PgSprintRepo::new(pool)),
        LiveRegistries {
            rooms: Arc::new(MemoryCallRooms::new()),
            presence: Arc::new(MemoryPresence::new()),
        },
        options.ice_servers,
    );
    api::rest::router(services.clone())
        .nest_service(
            "/mcp",
            api::mcp::service(services, options.mcp_allowed_hosts),
        )
        .fallback_service(ServeDir::new(options.web_dir))
}
