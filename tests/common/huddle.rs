//! Joins a channel's huddle over the signaling socket, as a browser would.

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::{Message, client::IntoClientRequest};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use super::TestApp;

pub struct Huddle {
    socket: WebSocketStream<MaybeTlsStream<TcpStream>>,
}

impl Huddle {
    /// Joins as `user` and waits for `welcome`.
    pub async fn join(app: &TestApp, channel: &str, user: &str) -> Huddle {
        let url = format!(
            "{}/channels/{channel}/call/ws",
            app.base.replace("http", "ws")
        );
        let mut request = url.into_client_request().unwrap();
        let auth = format!("Bearer {user}").parse().unwrap();
        request.headers_mut().insert("authorization", auth);
        let (mut socket, _) = tokio_tungstenite::connect_async(request).await.unwrap();
        socket
            .send(Message::Text(json!({"type": "join"}).to_string().into()))
            .await
            .unwrap();
        let mut huddle = Huddle { socket };
        let welcome = huddle.next().await;
        assert_eq!(welcome["type"], "welcome", "{welcome}");
        huddle
    }

    /// The next text message from the server (waits up to 5 s per frame).
    pub async fn next(&mut self) -> Value {
        loop {
            if let Some(v) = wait_once(&mut self.socket).await {
                return v;
            }
        }
    }

    /// Waits for the next message of the given type, skipping others.
    pub async fn next_of(&mut self, kind: &str) -> Value {
        loop {
            let msg = self.next().await;
            if msg["type"] == kind {
                return msg;
            }
        }
    }

    pub async fn leave(mut self) {
        let _ = self.socket.close(None).await;
    }
}

async fn wait_once(socket: &mut WebSocketStream<MaybeTlsStream<TcpStream>>) -> Option<Value> {
    let frame = tokio::time::timeout(std::time::Duration::from_secs(5), socket.next())
        .await
        .expect("no huddle message within 5 s")
        .expect("socket closed")
        .unwrap();
    match frame {
        Message::Text(text) => Some(serde_json::from_str(text.as_str()).unwrap()),
        _ => None,
    }
}
