use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use voltrs::prelude::*;

/// How long a sign-in lasts, in seconds.
pub const SESSION_TTL: u64 = 7 * 24 * 60 * 60;
/// Name of the encrypted cookie holding the session id.
pub const SESSION_COOKIE: &str = "session";

/// A signed-in device, listed on the dashboard.
#[model]
#[derive(Clone)]
pub struct Session {
    pub id: String,
    pub user_id: u64,
    pub user_agent: String,
    /// Unix seconds.
    pub created_at: u64,
    /// Unix seconds.
    pub expires_at: u64,
}

/// Server-side sessions. The cookie only carries a random id, so signing out revokes it for real.
#[derive(Default)]
pub struct SessionStore {
    sessions: Mutex<HashMap<String, Session>>,
}

impl SessionStore {
    pub fn create(&self, user_id: u64, user_agent: &str) -> Result<Session> {
        let now = now();
        let session = Session {
            id: uuid::Uuid::new_v4().simple().to_string(),
            user_id,
            user_agent: user_agent.chars().take(200).collect(),
            created_at: now,
            expires_at: now + SESSION_TTL,
        };
        let mut sessions = self.lock()?;
        sessions.retain(|_, s| s.expires_at > now);
        sessions.insert(session.id.clone(), session.clone());
        Ok(session)
    }

    pub fn get(&self, id: &str) -> Result<Option<Session>> {
        Ok(self.lock()?.get(id).filter(|s| s.expires_at > now()).cloned())
    }

    pub fn for_user(&self, user_id: u64) -> Result<Vec<Session>> {
        let now = now();
        let mut sessions: Vec<Session> =
            self.lock()?.values().filter(|s| s.user_id == user_id && s.expires_at > now).cloned().collect();
        sessions.sort_by_key(|s| std::cmp::Reverse(s.created_at));
        Ok(sessions)
    }

    /// Removes a session of `user_id`; ids of other users are ignored.
    pub fn revoke(&self, user_id: u64, id: &str) -> Result<()> {
        self.lock()?.retain(|key, s| !(key == id && s.user_id == user_id));
        Ok(())
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, HashMap<String, Session>>> {
        self.sessions.lock().map_err(|_| Error::internal("session store poisoned"))
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or_default()
}
