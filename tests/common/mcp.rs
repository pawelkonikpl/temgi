//! A minimal MCP client over streamable HTTP: initialize, then JSON-RPC calls whose replies
//! may come as JSON or as server-sent events.

use reqwest::Method;
use serde_json::{Value, json};

use super::TestApp;

const PROTOCOL: &str = "2025-06-18";

pub struct McpClient<'a> {
    app: &'a TestApp,
    session: String,
    next_id: u64,
}

impl<'a> McpClient<'a> {
    pub async fn connect(app: &'a TestApp) -> McpClient<'a> {
        let init = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": PROTOCOL, "capabilities": {},
            "clientInfo": {"name": "temgi-tests", "version": "1"}}});
        let res = base(app).json(&init).send().await.unwrap();
        assert!(res.status().is_success(), "initialize: {}", res.status());
        let session = res.headers()["mcp-session-id"]
            .to_str()
            .unwrap()
            .to_string();
        let client = McpClient {
            app,
            session,
            next_id: 2,
        };
        let note = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
        client.with_session().json(&note).send().await.unwrap();
        client
    }

    fn with_session(&self) -> reqwest::RequestBuilder {
        base(self.app)
            .header("mcp-session-id", &self.session)
            .header("mcp-protocol-version", PROTOCOL)
    }

    /// Sends a JSON-RPC request and returns its `result`.
    pub async fn rpc(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        let req = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        let text = self
            .with_session()
            .json(&req)
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        let reply = parse_reply(&text, id);
        reply["result"].clone()
    }

    /// Calls a tool; returns `(is_error, first text content)`.
    pub async fn tool(&mut self, name: &str, arguments: Value) -> (bool, String) {
        let result = self
            .rpc("tools/call", json!({"name": name, "arguments": arguments}))
            .await;
        let text = result["content"][0]["text"].as_str().unwrap_or_default();
        (result["isError"] == json!(true), text.to_string())
    }
}

fn base(app: &TestApp) -> reqwest::RequestBuilder {
    app.request(Method::POST, "/mcp")
        .header("accept", "application/json, text/event-stream")
}

/// Picks the JSON-RPC reply with the given id out of a JSON or SSE body.
fn parse_reply(text: &str, id: u64) -> Value {
    let candidates = text
        .lines()
        .filter_map(|l| l.strip_prefix("data:"))
        .map(str::trim)
        .chain(std::iter::once(text.trim()));
    candidates
        .filter_map(|c| serde_json::from_str::<Value>(c).ok())
        .find(|v| v["id"] == json!(id))
        .unwrap_or_else(|| panic!("no reply with id {id} in: {text}"))
}
