use temgi::{AppOptions, ServerOptions, build_app, config::Config, infra::postgres};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(env_filter())
        .init();
    let config = Config::from_env()?;
    let pool = postgres::connect(&config.database_url).await?;
    let options = AppOptions {
        server: ServerOptions {
            mcp_allowed_hosts: config.mcp_allowed_hosts,
            web_dir: config.web_dir,
            ice_servers: config.ice_servers,
            speech: config.speech,
        },
        auth: config.auth,
    };
    let app = build_app(pool, options)?;
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", config.port)).await?;
    tracing::info!(port = config.port, "temgi listening (REST + MCP at /mcp)");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

fn env_filter() -> tracing_subscriber::EnvFilter {
    tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
