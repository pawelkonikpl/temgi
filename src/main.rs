use std::sync::Arc;

use temgi::config::Config;
use temgi::config_turn::TurnConfig;
use temgi::domain::IdentityDirectory;
use temgi::domain::{Clock, SystemClock};
use temgi::infra::keycloak::KeycloakDirectory;
use temgi::infra::postgres;
use temgi::infra::turn::{ConfiguredIce, PeerPolicy, TurnIssuer, TurnServer};
use temgi::{AppOptions, ServerOptions, build_app};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(env_filter())
        .init();
    let config = Config::from_env()?;
    warn_if_ui_missing(&config.web_dir);
    let pool = postgres::connect(&config.database_url).await?;
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let turn = match &config.turn {
        Some(turn) => Some(start_turn(turn, clock.clone()).await?),
        None => None,
    };
    let ice = ConfiguredIce {
        stun: config.ice_servers,
        turn: config.turn.map(|t| TurnIssuer {
            secret: t.server.secret,
            urls: t.urls,
            ttl: t.ttl,
            clock,
        }),
    };
    let directory = match config.auth.directory.clone() {
        Some(settings) => {
            Some(Arc::new(KeycloakDirectory::new(settings)?) as Arc<dyn IdentityDirectory>)
        }
        None => {
            tracing::info!("KEYCLOAK_ADMIN_CLIENT_* unset: the admin panel offers no group search");
            None
        }
    };
    let options = AppOptions {
        server: ServerOptions {
            mcp_allowed_hosts: config.mcp_allowed_hosts,
            web_dir: config.web_dir,
            ice: Arc::new(ice),
            speech: config.speech,
            directory,
        },
        auth: config.auth,
    };
    let app = build_app(pool, options)?;
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", config.port)).await?;
    tracing::info!(port = config.port, "temgi listening (REST + MCP at /mcp)");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    if let Some(turn) = turn {
        turn.close().await;
    }
    Ok(())
}

async fn start_turn(turn: &TurnConfig, clock: Arc<dyn Clock>) -> anyhow::Result<TurnServer> {
    let policy = PeerPolicy::PublicOnly {
        server_ip: turn.server.public_ip,
        relay_ports: turn.server.relay_ports,
    };
    TurnServer::start(turn.server.clone(), policy, clock).await
}

/// The UI is a build output: say so at start instead of serving 404s to the browser.
fn warn_if_ui_missing(web_dir: &str) {
    if !std::path::Path::new(web_dir).join("index.html").is_file() {
        tracing::warn!(
            web_dir,
            "no index.html in WEB_DIR: build the UI with `cd web && bun install && bun run build`"
        );
    }
}

fn env_filter() -> tracing_subscriber::EnvFilter {
    tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
