//! Temgi prototype: tasks + team chat, exposed over REST and MCP.

pub mod api;
pub mod config;
pub mod domain;
pub mod infra;
pub mod service;

use std::sync::Arc;

use axum::{Router, middleware::from_fn_with_state};
use sqlx::PgPool;
use tower_http::services::ServeDir;

use crate::api::auth::{AuthState, CookieSettings, require_user};
use crate::config::AuthConfig;
use crate::domain::SystemClock;
use crate::infra::memory::{MemoryCallRooms, MemoryPresence, MemorySessions};
use crate::infra::oidc::OidcProvider;
use crate::infra::postgres::{
    PgBoardRepo, PgChatRepo, PgSprintRepo, PgTaskDetailsRepo, PgTaskRepo,
};
use crate::service::{AuthService, LiveRegistries, Services, SessionPolicy};

/// Everything `build_app` needs besides the database pool.
pub struct AppOptions {
    pub mcp_allowed_hosts: Vec<String>,
    pub web_dir: String,
    /// STUN/TURN URLs handed to browsers for calls.
    pub ice_servers: Vec<String>,
    pub auth: AuthConfig,
}

/// Wires repositories, services, both API layers and the static web UI into one router.
/// Everything but `/health`, `/auth/*` and the static UI requires a signed-in user.
pub fn build_app(pool: PgPool, options: AppOptions) -> anyhow::Result<Router> {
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
    let auth = auth_state(options.auth)?;
    let protected = api::rest::router(services.clone())
        .nest_service(
            "/mcp",
            api::mcp::service(services, options.mcp_allowed_hosts),
        )
        .layer(from_fn_with_state(auth.clone(), require_user));
    Ok(Router::new()
        .route("/health", axum::routing::get(|| async { "ok" }))
        .merge(api::auth::router(auth))
        .merge(protected)
        .fallback_service(ServeDir::new(options.web_dir)))
}

fn auth_state(config: AuthConfig) -> anyhow::Result<AuthState> {
    let issuer = config.oidc.issuer.clone();
    let provider = Arc::new(OidcProvider::new(config.oidc)?);
    let service = AuthService::new(
        provider.clone(),
        provider,
        Arc::new(MemorySessions::new()),
        Arc::new(SystemClock),
        SessionPolicy::default(),
    );
    Ok(AuthState {
        service,
        cookies: CookieSettings {
            secure: config.cookie_secure,
        },
        app_origin: config.app_origin,
        issuer,
    })
}
