use std::sync::Arc;

use serde_json::Value;
use uuid::Uuid;

use crate::domain::{
    ActiveCall, CallRooms, ChatRepo, DomainResult, MediaState, Participant, PeerOutbox, ServerMsg,
    validate_participant_name,
};

/// Huddle use cases: joining a channel's call and relaying signaling inside it.
#[derive(Clone)]
pub struct CallService {
    chat: Arc<dyn ChatRepo>,
    rooms: Arc<dyn CallRooms>,
    ice_servers: Arc<Vec<String>>,
}

impl CallService {
    pub fn new(
        chat: Arc<dyn ChatRepo>,
        rooms: Arc<dyn CallRooms>,
        ice_servers: Vec<String>,
    ) -> Self {
        Self {
            chat,
            rooms,
            ice_servers: Arc::new(ice_servers),
        }
    }

    /// STUN/TURN URLs handed to browsers.
    pub fn ice_servers(&self) -> &[String] {
        &self.ice_servers
    }

    /// Adds a participant to the channel's room and tells the others.
    /// Returns the new participant and the ones already in the room.
    pub async fn join(
        &self,
        channel: &str,
        name: &str,
        outbox: Arc<dyn PeerOutbox>,
    ) -> DomainResult<(Participant, Vec<Participant>)> {
        let name = validate_participant_name(name)?;
        self.chat.channel_by_name(channel).await?;
        let me = Participant {
            peer_id: Uuid::new_v4(),
            name,
            state: MediaState::default(),
        };
        let others = self.rooms.join(channel, me.clone(), outbox)?;
        self.rooms.broadcast(
            channel,
            me.peer_id,
            ServerMsg::PeerJoined { peer: me.clone() },
        );
        Ok((me, others))
    }

    pub fn leave(&self, channel: &str, peer_id: Uuid) {
        self.rooms.leave(channel, peer_id);
        self.rooms
            .broadcast(channel, peer_id, ServerMsg::PeerLeft { peer_id });
    }

    /// Forwards an opaque SDP/ICE payload to one participant of the same room.
    pub fn relay(&self, channel: &str, from: Uuid, to: Uuid, data: Value) -> DomainResult<()> {
        self.rooms
            .send_to(channel, to, ServerMsg::Signal { from, data })
    }

    pub fn set_state(&self, channel: &str, peer_id: Uuid, state: MediaState) -> DomainResult<()> {
        self.rooms.set_state(channel, peer_id, state)?;
        self.rooms
            .broadcast(channel, peer_id, ServerMsg::State { peer_id, state });
        Ok(())
    }

    /// Returns `NotFound` when the channel does not exist.
    pub async fn participants(&self, channel: &str) -> DomainResult<Vec<Participant>> {
        self.chat.channel_by_name(channel).await?;
        Ok(self.rooms.participants(channel))
    }

    pub fn active(&self) -> Vec<ActiveCall> {
        self.rooms.active()
    }
}
