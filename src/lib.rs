//! Temgi prototype: tasks + team chat, exposed over REST and MCP.

pub mod api;
pub mod config;
pub mod config_speech;
pub mod config_turn;
pub mod domain;
pub mod infra;
pub mod service;

use std::sync::Arc;

use axum::{Router, middleware::from_fn_with_state};
use sqlx::PgPool;
use tower_http::services::ServeDir;

use crate::api::auth::{AuthState, CookieSettings, require_user};
use crate::config::AuthConfig;
use crate::config_speech::SpeechOptions;
use crate::domain::{IceCredentials, IdentityDirectory, SystemClock};
use crate::infra::memory::{MemoryCallRooms, MemoryPresence, MemorySessions};
use crate::infra::oidc::OidcProvider;
use crate::infra::postgres::{
    PgBoardRepo, PgChatRepo, PgSprintRepo, PgTaskDetailsRepo, PgTaskRepo, PgTranscriptRepo,
};
use crate::infra::speech::{OllamaSummarizer, WhisperStt};
use crate::service::{
    AuthService, Externals, LiveRegistries, Repos, Services, SessionPolicy, SpeechEngines,
};

/// Server settings `build_app` needs besides the database pool and authentication.
pub struct ServerOptions {
    pub mcp_allowed_hosts: Vec<String>,
    pub web_dir: String,
    /// STUN servers and, when TURN is on, fresh TURN credentials for each user.
    pub ice: Arc<dyn IceCredentials>,
    /// Huddle transcription engines; all `None` turns it off.
    pub speech: SpeechOptions,
    /// Keycloak's group and user directory for the admin panel; `None` turns the search off.
    pub directory: Option<Arc<dyn IdentityDirectory>>,
}

/// Everything `build_app` needs besides the database pool.
pub struct AppOptions {
    pub server: ServerOptions,
    pub auth: AuthConfig,
}

/// Wires repositories, services, both API layers and the static web UI into one router,
/// signing users in through the configured OpenID Connect provider.
pub fn build_app(pool: PgPool, options: AppOptions) -> anyhow::Result<Router> {
    let auth = auth_state(options.auth)?;
    build_router(pool, options.server, auth)
}

/// `build_app` with a ready-made authentication state, so tests can sign users in through a
/// fake identity provider. Everything but `/health`, `/auth/*` and the static UI requires a
/// signed-in user.
pub fn build_router(
    pool: PgPool,
    server: ServerOptions,
    auth: AuthState,
) -> anyhow::Result<Router> {
    let repos = Repos {
        tasks: Arc::new(PgTaskRepo::new(pool.clone())),
        chat: Arc::new(PgChatRepo::new(pool.clone())),
        boards: Arc::new(PgBoardRepo::new(pool.clone())),
        details: Arc::new(PgTaskDetailsRepo::new(pool.clone())),
        sprints: Arc::new(PgSprintRepo::new(pool.clone())),
        transcripts: Arc::new(PgTranscriptRepo::new(pool)),
    };
    let live = LiveRegistries {
        rooms: Arc::new(MemoryCallRooms::new()),
        presence: Arc::new(MemoryPresence::new()),
    };
    let engines = speech_engines(server.speech)?;
    let ext = Externals {
        ice: server.ice,
        engines,
        directory: server.directory,
    };
    let services = Services::new(repos, live, ext);
    let protected = api::rest::router(services.clone())
        .nest_service(
            "/mcp",
            api::mcp::service(services, server.mcp_allowed_hosts),
        )
        .layer(from_fn_with_state(auth.clone(), require_user));
    Ok(Router::new()
        .route("/health", axum::routing::get(|| async { "ok" }))
        .merge(api::auth::router(auth))
        .merge(protected)
        .fallback_service(ServeDir::new(server.web_dir)))
}

fn speech_engines(options: SpeechOptions) -> anyhow::Result<SpeechEngines> {
    let stt = match options.stt {
        Some(s) => Some(Arc::new(WhisperStt::new(s)?) as Arc<dyn domain::SpeechToText>),
        None => None,
    };
    let summarizer = match options.ollama {
        Some(s) => Some(Arc::new(OllamaSummarizer::new(s)?) as Arc<dyn domain::Summarizer>),
        None => None,
    };
    Ok(SpeechEngines {
        stt,
        summarizer,
        grace: options.grace,
    })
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
    )
    .with_admin_role(config.admin_role);
    Ok(AuthState {
        service,
        cookies: CookieSettings {
            secure: config.cookie_secure,
        },
        app_origin: config.app_origin,
        issuer,
    })
}
