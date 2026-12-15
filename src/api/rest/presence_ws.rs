//! `GET /presence/ws`: the presence socket.
//! Protocol: the first client message must be `hello`; the server answers `snapshot`,
//! then sends `presence` / `offline` for other users until the socket closes.
//! A socket silent for longer than `IDLE_TIMEOUT` is closed (clients `ping` every 25 s).

use std::sync::Arc;
use std::time::Duration;

use axum::{
    Extension,
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::Response,
};
use tokio::{sync::mpsc, time::Instant};
use uuid::Uuid;

use crate::domain::{
    ClientPresenceMsg, CurrentUser, MAX_PRESENCE_BYTES, PresenceOutbox, ServerPresenceMsg,
};
use crate::service::{PresenceService, Services};

/// Frames above this are dropped by the transport; smaller oversize ones get `too_large`.
const MAX_FRAME_BYTES: usize = 64 * 1024;
const HELLO_TIMEOUT: Duration = Duration::from_secs(10);
const IDLE_TIMEOUT: Duration = Duration::from_secs(60);

struct ChannelOutbox(mpsc::UnboundedSender<ServerPresenceMsg>);

impl PresenceOutbox for ChannelOutbox {
    fn send(&self, msg: ServerPresenceMsg) {
        // The receiver is gone only once the socket task ended; nothing to deliver then.
        let _ = self.0.send(msg);
    }
}

/// The connecting user comes from the auth guard, never from the `hello` message.
pub async fn upgrade(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    ws: WebSocketUpgrade,
) -> Response {
    ws.max_message_size(MAX_FRAME_BYTES)
        .on_upgrade(move |socket| run(socket, s.presence, user))
}

async fn run(mut socket: WebSocket, presence: PresenceService, user: CurrentUser) {
    let (tx, mut rx) = mpsc::unbounded_channel();
    let Some(conn) = handshake(&mut socket, &presence, &user, tx).await else {
        let _ = socket.send(Message::Close(None)).await;
        return;
    };
    let idle = tokio::time::sleep(IDLE_TIMEOUT);
    tokio::pin!(idle);
    loop {
        tokio::select! {
            incoming = socket.recv() => match incoming {
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                Some(Ok(msg)) => {
                    idle.as_mut().reset(Instant::now() + IDLE_TIMEOUT);
                    if let Message::Text(text) = msg
                        && let Some(reply) = handle(&presence, conn, text.as_str())
                        && send(&mut socket, &reply).await.is_err()
                    {
                        break;
                    }
                }
            },
            outgoing = rx.recv() => match outgoing {
                Some(msg) => if send(&mut socket, &msg).await.is_err() { break; },
                None => break,
            },
            () = &mut idle => break,
        }
    }
    presence.disconnect(conn);
}

/// Waits for `hello`, registers the connection and sends `snapshot`.
/// Sends an `error` and returns `None` when the hello is missing or invalid.
async fn handshake(
    socket: &mut WebSocket,
    presence: &PresenceService,
    user: &CurrentUser,
    tx: mpsc::UnboundedSender<ServerPresenceMsg>,
) -> Option<Uuid> {
    let first = tokio::time::timeout(HELLO_TIMEOUT, socket.recv()).await;
    let Ok(Some(Ok(Message::Text(text)))) = first else {
        return None;
    };
    if text.len() > MAX_PRESENCE_BYTES {
        return reject(socket, too_large()).await;
    }
    let Ok(ClientPresenceMsg::Hello {
        status,
        text,
        in_huddle,
    }) = serde_json::from_str(text.as_str())
    else {
        return reject(
            socket,
            ServerPresenceMsg::error("bad_request", "first message must be hello"),
        )
        .await;
    };
    let outbox = Arc::new(ChannelOutbox(tx));
    match presence.connect(user, &status, &text, in_huddle, outbox) {
        Ok((conn, users)) => {
            if send(socket, &ServerPresenceMsg::Snapshot { users })
                .await
                .is_err()
            {
                presence.disconnect(conn);
                return None;
            }
            Some(conn)
        }
        Err(e) => reject(socket, ServerPresenceMsg::from_domain(&e)).await,
    }
}

async fn reject(socket: &mut WebSocket, msg: ServerPresenceMsg) -> Option<Uuid> {
    let _ = send(socket, &msg).await;
    None
}

fn too_large() -> ServerPresenceMsg {
    ServerPresenceMsg::error(
        "too_large",
        format!("message exceeds {MAX_PRESENCE_BYTES} bytes"),
    )
}

/// Applies one client message; returns the reply for the sender, if any.
fn handle(presence: &PresenceService, conn: Uuid, text: &str) -> Option<ServerPresenceMsg> {
    if text.len() > MAX_PRESENCE_BYTES {
        return Some(too_large());
    }
    let result = match serde_json::from_str::<ClientPresenceMsg>(text) {
        Ok(ClientPresenceMsg::Ping) => return Some(ServerPresenceMsg::Pong),
        Ok(ClientPresenceMsg::Status {
            status,
            text,
            in_huddle,
        }) => presence.update(conn, &status, &text, in_huddle),
        Ok(ClientPresenceMsg::Hello { .. }) => {
            return Some(ServerPresenceMsg::error(
                "bad_request",
                "already said hello",
            ));
        }
        Err(e) => return Some(ServerPresenceMsg::error("bad_request", e.to_string())),
    };
    result.err().map(|e| ServerPresenceMsg::from_domain(&e))
}

async fn send(socket: &mut WebSocket, msg: &ServerPresenceMsg) -> Result<(), axum::Error> {
    let text = serde_json::to_string(msg).expect("server messages always serialize");
    socket.send(Message::Text(text.into())).await
}
