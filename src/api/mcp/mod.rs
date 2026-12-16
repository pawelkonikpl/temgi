//! MCP server exposing Temgi task context to LLM clients over streamable HTTP.

mod args;
mod tools;

use std::sync::Arc;

use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};

use crate::service::Services;
pub use tools::TemgiMcp;

/// Builds the tower service mounted at `/mcp`.
/// `allowed_hosts` guards against DNS rebinding; add the host clients use to reach the server.
pub fn service(
    services: Services,
    allowed_hosts: Vec<String>,
) -> StreamableHttpService<TemgiMcp, LocalSessionManager> {
    let config = StreamableHttpServerConfig::default().with_allowed_hosts(allowed_hosts);
    StreamableHttpService::new(
        move || Ok(TemgiMcp::new(services.clone())),
        Arc::new(LocalSessionManager::default()),
        config,
    )
}
