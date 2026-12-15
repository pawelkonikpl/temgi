use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

use uuid::Uuid;

use crate::domain::{
    ActiveCall, CallRooms, DomainError, DomainResult, MAX_PARTICIPANTS, MediaState, Participant,
    PeerOutbox, ServerMsg,
};

struct Member {
    info: Participant,
    outbox: Arc<dyn PeerOutbox>,
}

/// Call rooms held in memory; a restart ends every call.
#[derive(Default)]
pub struct MemoryCallRooms {
    /// Channel name -> members in join order.
    rooms: Mutex<BTreeMap<String, Vec<Member>>>,
}

impl MemoryCallRooms {
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> MutexGuard<'_, BTreeMap<String, Vec<Member>>> {
        // A panic while holding the lock leaves plain data behind; keep serving.
        self.rooms.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn not_in_room(peer_id: Uuid) -> DomainError {
    DomainError::NotFound(format!("participant {peer_id}"))
}

impl CallRooms for MemoryCallRooms {
    fn join(
        &self,
        room: &str,
        peer: Participant,
        outbox: Arc<dyn PeerOutbox>,
    ) -> DomainResult<Vec<Participant>> {
        let mut rooms = self.lock();
        let members = rooms.entry(room.to_string()).or_default();
        if members.len() >= MAX_PARTICIPANTS {
            return Err(DomainError::Conflict(format!(
                "huddle is full ({MAX_PARTICIPANTS}/{MAX_PARTICIPANTS})"
            )));
        }
        let others = members.iter().map(|m| m.info.clone()).collect();
        members.push(Member { info: peer, outbox });
        Ok(others)
    }

    fn leave(&self, room: &str, peer_id: Uuid) {
        let mut rooms = self.lock();
        if let Some(members) = rooms.get_mut(room) {
            members.retain(|m| m.info.peer_id != peer_id);
            if members.is_empty() {
                rooms.remove(room);
            }
        }
    }

    fn send_to(&self, room: &str, to: Uuid, msg: ServerMsg) -> DomainResult<()> {
        let rooms = self.lock();
        let member = rooms
            .get(room)
            .and_then(|ms| ms.iter().find(|m| m.info.peer_id == to))
            .ok_or_else(|| not_in_room(to))?;
        member.outbox.send(msg);
        Ok(())
    }

    fn broadcast(&self, room: &str, except: Uuid, msg: ServerMsg) {
        let rooms = self.lock();
        for member in rooms.get(room).into_iter().flatten() {
            if member.info.peer_id != except {
                member.outbox.send(msg.clone());
            }
        }
    }

    fn set_state(&self, room: &str, peer_id: Uuid, state: MediaState) -> DomainResult<()> {
        let mut rooms = self.lock();
        let member = rooms
            .get_mut(room)
            .and_then(|ms| ms.iter_mut().find(|m| m.info.peer_id == peer_id))
            .ok_or_else(|| not_in_room(peer_id))?;
        member.info.state = state;
        Ok(())
    }

    fn participants(&self, room: &str) -> Vec<Participant> {
        let rooms = self.lock();
        rooms
            .get(room)
            .map(|ms| ms.iter().map(|m| m.info.clone()).collect())
            .unwrap_or_default()
    }

    fn active(&self) -> Vec<ActiveCall> {
        self.lock()
            .iter()
            .map(|(channel, ms)| ActiveCall {
                channel: channel.clone(),
                participants: ms.len(),
            })
            .collect()
    }
}

