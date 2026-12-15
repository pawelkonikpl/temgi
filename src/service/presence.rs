use std::sync::Arc;

use uuid::Uuid;

use crate::domain::{
    CurrentUser, DomainResult, PresenceOutbox, PresenceRegistry, PresenceUser, ServerPresenceMsg,
    validate_presence_name, validate_presence_update,
};

/// Presence use cases: a connection says hello, changes its status and goes away;
/// every change is broadcast to the other connections.
#[derive(Clone)]
pub struct PresenceService {
    registry: Arc<dyn PresenceRegistry>,
}

impl PresenceService {
    pub fn new(registry: Arc<dyn PresenceRegistry>) -> Self {
        Self { registry }
    }

    /// Registers a connection and tells the others.
    /// Returns its id and every online user, including the caller.
    pub fn connect(
        &self,
        user: &CurrentUser,
        status: &str,
        text: &str,
        in_huddle: bool,
        outbox: Arc<dyn PresenceOutbox>,
    ) -> DomainResult<(Uuid, Vec<PresenceUser>)> {
        validate_presence_name(&user.name)?;
        let update = validate_presence_update(status, text, in_huddle)?;
        let conn = Uuid::new_v4();
        let change = self.registry.connect(conn, user, update, outbox);
        self.announce(conn, change.into_msg());
        Ok((conn, self.registry.list()))
    }

    /// Changes one connection's status; returns `Validation` and changes nothing when invalid.
    pub fn update(
        &self,
        conn: Uuid,
        status: &str,
        text: &str,
        in_huddle: bool,
    ) -> DomainResult<()> {
        let update = validate_presence_update(status, text, in_huddle)?;
        let change = self.registry.update(conn, update)?;
        // The sender hears it too: its own entry shows the effective status (e.g. huddle).
        self.announce(Uuid::nil(), change.into_msg());
        Ok(())
    }

    pub fn disconnect(&self, conn: Uuid) {
        let change = self.registry.disconnect(conn);
        self.announce(conn, change.into_msg());
    }

    /// Online users, sorted as `PresenceRegistry::list` describes.
    pub fn list(&self) -> Vec<PresenceUser> {
        self.registry.list()
    }

    /// Broadcasts `msg` to every connection except `except` (`Uuid::nil()` excludes no one).
    fn announce(&self, except: Uuid, msg: Option<ServerPresenceMsg>) {
        if let Some(msg) = msg {
            self.registry.broadcast(except, msg);
        }
    }
}
