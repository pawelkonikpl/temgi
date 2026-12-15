use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, MutexGuard};

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::{
    DomainError, DomainResult, PresenceChange, PresenceOutbox, PresenceRegistry, PresenceStatus,
    PresenceUpdate, PresenceUser, ServerPresenceMsg,
};

struct Conn {
    name: String,
    update: PresenceUpdate,
    /// Order of the last hello/status; the highest one decides the user's status and text.
    seq: u64,
    outbox: Arc<dyn PresenceOutbox>,
}

#[derive(Default)]
struct State {
    conns: HashMap<Uuid, Conn>,
    /// User name -> when they came online.
    since: BTreeMap<String, DateTime<Utc>>,
    seq: u64,
}

impl State {
    fn next_seq(&mut self) -> u64 {
        self.seq += 1;
        self.seq
    }

    /// The user as others see them; `None` when no connection of theirs is open.
    fn user(&self, name: &str) -> Option<PresenceUser> {
        let since = *self.since.get(name)?;
        let mine = self.conns.values().filter(|c| c.name == name);
        let latest = mine.clone().max_by_key(|c| c.seq)?;
        let in_huddle = mine.clone().any(|c| c.update.in_huddle);
        Some(PresenceUser {
            name: name.to_string(),
            status: if in_huddle {
                PresenceStatus::Huddle
            } else {
                latest.update.status
            },
            text: latest.update.text.clone(),
            since,
        })
    }
}

/// Compares the user's view before and after an operation.
fn change(name: &str, before: Option<PresenceUser>, after: Option<PresenceUser>) -> PresenceChange {
    match (before, after) {
        (_, None) => PresenceChange::Offline(name.to_string()),
        (Some(b), Some(a)) if b == a => PresenceChange::Unchanged,
        (_, Some(a)) => PresenceChange::Changed(a),
    }
}

/// Presence held in memory; a restart drops every connection and clients reconnect.
#[derive(Default)]
pub struct MemoryPresence {
    state: Mutex<State>,
}

impl MemoryPresence {
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        // A panic while holding the lock leaves plain data behind; keep serving.
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl PresenceRegistry for MemoryPresence {
    fn connect(
        &self,
        conn: Uuid,
        name: &str,
        update: PresenceUpdate,
        outbox: Arc<dyn PresenceOutbox>,
    ) -> PresenceChange {
        let mut st = self.lock();
        let before = st.user(name);
        let seq = st.next_seq();
        st.since.entry(name.to_string()).or_insert_with(Utc::now);
        st.conns.insert(
            conn,
            Conn {
                name: name.to_string(),
                update,
                seq,
                outbox,
            },
        );
        let after = st.user(name);
        change(name, before, after)
    }

    fn update(&self, conn: Uuid, update: PresenceUpdate) -> DomainResult<PresenceChange> {
        let mut st = self.lock();
        let name = st
            .conns
            .get(&conn)
            .map(|c| c.name.clone())
            .ok_or_else(|| DomainError::NotFound(format!("presence connection {conn}")))?;
        let before = st.user(&name);
        let seq = st.next_seq();
        if let Some(c) = st.conns.get_mut(&conn) {
            c.update = update;
            c.seq = seq;
        }
        let after = st.user(&name);
        Ok(change(&name, before, after))
    }

    fn disconnect(&self, conn: Uuid) -> PresenceChange {
        let mut st = self.lock();
        let Some(name) = st.conns.get(&conn).map(|c| c.name.clone()) else {
            return PresenceChange::Unchanged;
        };
        let before = st.user(&name);
        st.conns.remove(&conn);
        if !st.conns.values().any(|c| c.name == name) {
            st.since.remove(&name);
        }
        let after = st.user(&name);
        change(&name, before, after)
    }

    fn list(&self) -> Vec<PresenceUser> {
        let st = self.lock();
        let mut users: Vec<_> = st.since.keys().filter_map(|n| st.user(n)).collect();
        users.sort_by(|a, b| (a.status.rank(), &a.name).cmp(&(b.status.rank(), &b.name)));
        users
    }

    fn broadcast(&self, except: Uuid, msg: ServerPresenceMsg) {
        let st = self.lock();
        for (id, c) in &st.conns {
            if *id != except {
                c.outbox.send(msg.clone());
            }
        }
    }
}
