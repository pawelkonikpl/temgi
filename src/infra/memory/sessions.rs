//! Sessions and login transactions in process memory: a restart signs everyone out.

use std::collections::HashMap;
use std::sync::Mutex;

use chrono::{DateTime, Utc};

use crate::domain::{LoginTransaction, Session, SessionStore};

#[derive(Default)]
pub struct MemorySessions {
    sessions: Mutex<HashMap<String, Session>>,
    logins: Mutex<HashMap<String, LoginTransaction>>,
}

impl MemorySessions {
    pub fn new() -> Self {
        Self::default()
    }
}

impl SessionStore for MemorySessions {
    fn insert_session(&self, id: &str, session: Session) {
        lock(&self.sessions).insert(id.to_string(), session);
    }

    fn session(&self, id: &str) -> Option<Session> {
        lock(&self.sessions).get(id).cloned()
    }

    fn touch_session(&self, id: &str, at: DateTime<Utc>) {
        if let Some(s) = lock(&self.sessions).get_mut(id) {
            s.last_seen_at = at;
        }
    }

    fn remove_session(&self, id: &str) -> Option<Session> {
        lock(&self.sessions).remove(id)
    }

    fn insert_login(&self, id: &str, login: LoginTransaction) {
        lock(&self.logins).insert(id.to_string(), login);
    }

    fn take_login(&self, id: &str) -> Option<LoginTransaction> {
        lock(&self.logins).remove(id)
    }

    fn retain(
        &self,
        keep_session: &dyn Fn(&Session) -> bool,
        keep_login: &dyn Fn(&LoginTransaction) -> bool,
    ) {
        lock(&self.sessions).retain(|_, s| keep_session(s));
        lock(&self.logins).retain(|_, l| keep_login(l));
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    // A panic while holding the lock leaves plain maps behind, still usable.
    m.lock().unwrap_or_else(|e| e.into_inner())
}
