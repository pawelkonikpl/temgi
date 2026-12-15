use anyhow::Context;

/// Runtime configuration read from environment variables.
pub struct Config {
    pub database_url: String,
    pub port: u16,
    /// Hosts accepted by the MCP endpoint (DNS rebinding protection).
    pub mcp_allowed_hosts: Vec<String>,
    /// Directory with the static web UI, served at `/`.
    pub web_dir: String,
    /// STUN/TURN URLs for calls (`ICE_SERVERS`, comma-separated).
    pub ice_servers: Vec<String>,
}

const DEFAULT_ICE_SERVERS: &str = "stun:stun.l.google.com:19302";

fn list_var(name: &str, default: &str) -> Vec<String> {
    std::env::var(name)
        .unwrap_or_else(|_| default.into())
        .split(',')
        .map(|h| h.trim().to_string())
        .filter(|h| !h.is_empty())
        .collect()
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL must be set")?;
        let port = std::env::var("PORT")
            .ok()
            .map(|p| p.parse())
            .transpose()?
            .unwrap_or(3000);
        let mcp_allowed_hosts = list_var("MCP_ALLOWED_HOSTS", "localhost,127.0.0.1,::1");
        let ice_servers = list_var("ICE_SERVERS", DEFAULT_ICE_SERVERS);
        let web_dir = std::env::var("WEB_DIR").unwrap_or_else(|_| "web".into());
        Ok(Self {
            database_url,
            port,
            mcp_allowed_hosts,
            web_dir,
            ice_servers,
        })
    }
}
