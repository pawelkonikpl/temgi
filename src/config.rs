use anyhow::Context;

/// Runtime configuration read from environment variables.
pub struct Config {
    pub database_url: String,
    pub port: u16,
    /// Hosts accepted by the MCP endpoint (DNS rebinding protection).
    pub mcp_allowed_hosts: Vec<String>,
    /// Directory with the static web UI, served at `/`.
    pub web_dir: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL must be set")?;
        let port = std::env::var("PORT")
            .ok()
            .map(|p| p.parse())
            .transpose()?
            .unwrap_or(3000);
        let mcp_allowed_hosts = std::env::var("MCP_ALLOWED_HOSTS")
            .unwrap_or_else(|_| "localhost,127.0.0.1,::1".into())
            .split(',')
            .map(|h| h.trim().to_string())
            .filter(|h| !h.is_empty())
            .collect();
        let web_dir = std::env::var("WEB_DIR").unwrap_or_else(|_| "web".into());
        Ok(Self {
            database_url,
            port,
            mcp_allowed_hosts,
            web_dir,
        })
    }
}
