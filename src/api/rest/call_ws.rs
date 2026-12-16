//! `GET /channels/{name}/call/ws`: the huddle signaling socket.
//! Protocol: the first client message must be `join`; the server answers
//! `welcome`, then relays `signal` and `state` messages until the socket closes.

use std::sync::Arc;
use std::time::Duration;

use axum::{
    Extension,
    extract::{
        Path, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::Response,
};
use tokio::sync::mpsc;

use crate::domain::{ClientMsg, CurrentUser, MAX_SIGNAL_BYTES, Participant, PeerOutbox, ServerMsg};
use crate::service::{CallService, Services};

/// Frames above this are dropped by the transport; smaller oversize ones get `too_large`.
const MAX_FRAME_BYTES: usize = 1024 * 1024;
const JOIN_TIMEOUT: Duration = Duration::from_secs(10);

struct ChannelOutbox(mpsc::UnboundedSender<ServerMsg>);

impl PeerOutbox for ChannelOutbox {
    fn send(&self, msg: ServerMsg) {
        // The receiver is gone only once the socket task ended; nothing to deliver then.
        let _ = self.0.send(msg);
    }
}

/// The participant's name comes from the signed-in user, never from the `join` message.
pub async fn upgrade(
    State(s): State<Services>,
    Extension(user): Extension<CurrentUser>,
    Path(channel): Path<String>,
    ws: WebSocketUpgrade,
) -> Response {
    ws.max_message_size(MAX_FRAME_BYTES)
        .on_upgrade(move |socket| run(socket, s, channel, user))
}

async fn run(mut socket: WebSocket, services: Services, channel: String, user: CurrentUser) {
    let calls = services.calls.clone();
    let (tx, mut rx) = mpsc::unbounded_channel();
    let Some(me) = handshake(&mut socket, &calls, &channel, &user, tx).await else {
        let _ = socket.send(Message::Close(None)).await;
        return;
    };
    if let Some(note) = services.transcripts.welcome_note(&channel).await
        && send(&mut socket, &note).await.is_err()
    {
        leave(&services, &channel, me.peer_id).await;
        return;
    }
    loop {
        tokio::select! {
            incoming = socket.recv() => match incoming {
                Some(Ok(Message::Text(text))) => {
                    if let Some(reply) = handle(&calls, &channel, &me, text.as_str())
                        && send(&mut socket, &reply).await.is_err()
                    {
                        break;
                    }
                }
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                Some(Ok(_)) => {}
            },
            outgoing = rx.recv() => match outgoing {
                Some(msg) => if send(&mut socket, &msg).await.is_err() { break; },
                None => break,
            },
        }
    }
    leave(&services, &channel, me.peer_id).await;
}

/// Leaves the room; the last one out stops a running transcription.
async fn leave(services: &Services, channel: &str, peer_id: uuid::Uuid) {
    services.calls.leave(channel, peer_id);
    if services.calls.active().iter().all(|c| c.channel != channel) {
        services.transcripts.room_closed(channel).await;
    }
}

/// Waits for `join`, registers the participant and sends `welcome`.
/// Sends an `error` and returns `None` when the client may not join.
async fn handshake(
    socket: &mut WebSocket,
    calls: &CallService,
    channel: &str,
    user: &CurrentUser,
    tx: mpsc::UnboundedSender<ServerMsg>,
) -> Option<Participant> {
    let first = tokio::time::timeout(JOIN_TIMEOUT, socket.recv()).await;
    match first {
        Ok(Some(Ok(Message::Text(text)))) => match serde_json::from_str(text.as_str()) {
            Ok(ClientMsg::Join {}) => {}
            _ => {
                return reject(
                    socket,
                    ServerMsg::error("bad_request", "first message must be join"),
                )
                .await;
            }
        },
        _ => return None,
    };
    match calls.join(channel, user, Arc::new(ChannelOutbox(tx))).await {
        Ok((me, peers)) => {
            let welcome = ServerMsg::Welcome {
                peer_id: me.peer_id,
                peers,
            };
            if send(socket, &welcome).await.is_err() {
                calls.leave(channel, me.peer_id);
                return None;
            }
            Some(me)
        }
        Err(e) => reject(socket, ServerMsg::from_domain(&e)).await,
    }
}

async fn reject(socket: &mut WebSocket, msg: ServerMsg) -> Option<Participant> {
    let _ = send(socket, &msg).await;
    None
}

/// Applies one client message; returns an error to send back to the sender, if any.
fn handle(calls: &CallService, channel: &str, me: &Participant, text: &str) -> Option<ServerMsg> {
    if text.len() > MAX_SIGNAL_BYTES {
        return Some(ServerMsg::error(
            "too_large",
            format!("message exceeds {MAX_SIGNAL_BYTES} bytes"),
        ));
    }
    let result = match serde_json::from_str::<ClientMsg>(text) {
        Ok(ClientMsg::Signal { to, data }) => calls.relay(channel, me.peer_id, to, data),
        Ok(ClientMsg::State(state)) => calls.set_state(channel, me.peer_id, state),
        Ok(ClientMsg::Join { .. }) => {
            return Some(ServerMsg::error("bad_request", "already joined"));
        }
        Err(e) => return Some(ServerMsg::error("bad_request", e.to_string())),
    };
    result.err().map(|e| ServerMsg::from_domain(&e))
}

async fn send(socket: &mut WebSocket, msg: &ServerMsg) -> Result<(), axum::Error> {
    let text = serde_json::to_string(msg).expect("server messages always serialize");
    socket.send(Message::Text(text.into())).await
}
