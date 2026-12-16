//! Sessions in Redis: each one a key that expires with it, plus a set of ids per user for the device list.

use async_trait::async_trait;
use redis::aio::ConnectionManager;
use voltrs::Result;
use voltrs::serde_json;

use crate::app::{ResultExt, now};
use crate::auth::domain::{Session, SessionRepository};

pub struct RedisSessions {
    redis: ConnectionManager,
}

impl RedisSessions {
    pub fn new(redis: ConnectionManager) -> Self {
        Self { redis }
    }

    fn key(id: &str) -> String {
        format!("session:{id}")
    }

    fn user_key(user_id: &str) -> String {
        format!("user_sessions:{user_id}")
    }

    async fn ids(&self, user_id: &str) -> Result<Vec<String>> {
        redis::cmd("SMEMBERS")
            .arg(Self::user_key(user_id))
            .query_async(&mut self.redis.clone())
            .await
            .or_internal("cannot list sessions")
    }

    async fn remove(&self, user_id: &str, ids: &[String]) -> Result<()> {
        if ids.is_empty() {
            return Ok(());
        }
        let keys: Vec<String> = ids.iter().map(|id| Self::key(id)).collect();
        redis::pipe()
            .cmd("DEL")
            .arg(keys)
            .ignore()
            .cmd("SREM")
            .arg(Self::user_key(user_id))
            .arg(ids)
            .ignore()
            .query_async::<()>(&mut self.redis.clone())
            .await
            .or_internal("cannot revoke sessions")
    }
}

#[async_trait]
impl SessionRepository for RedisSessions {
    async fn create(&self, session: &Session) -> Result<()> {
        let ttl = (session.expires_at - now()).max(1);
        let value = serde_json::to_string(session).or_internal("cannot encode the session")?;
        redis::pipe()
            .cmd("SET")
            .arg(Self::key(&session.id))
            .arg(value)
            .arg("EX")
            .arg(ttl)
            .ignore()
            .cmd("SADD")
            .arg(Self::user_key(&session.user_id))
            .arg(&session.id)
            .ignore()
            .cmd("EXPIRE")
            .arg(Self::user_key(&session.user_id))
            .arg(ttl)
            .arg("GT")
            .ignore()
            .query_async::<()>(&mut self.redis.clone())
            .await
            .or_internal("cannot create the session")
    }

    async fn get(&self, id: &str) -> Result<Option<Session>> {
        let value: Option<String> = redis::cmd("GET")
            .arg(Self::key(id))
            .query_async(&mut self.redis.clone())
            .await
            .or_internal("cannot load")?;
        Ok(value.and_then(|value| serde_json::from_str(&value).ok()))
    }

    async fn for_user(&self, user_id: &str) -> Result<Vec<Session>> {
        let ids = self.ids(user_id).await?;
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let keys: Vec<String> = ids.iter().map(|id| Self::key(id)).collect();
        let values: Vec<Option<String>> =
            redis::cmd("MGET").arg(keys).query_async(&mut self.redis.clone()).await.or_internal("cannot list")?;
        let (mut live, mut gone) = (Vec::new(), Vec::new());
        for (id, value) in ids.into_iter().zip(values) {
            match value.and_then(|value| serde_json::from_str::<Session>(&value).ok()) {
                Some(session) => live.push(session),
                None => gone.push(id),
            }
        }
        self.remove(user_id, &gone).await?;
        live.sort_by_key(|session| std::cmp::Reverse(session.created_at));
        Ok(live)
    }

    async fn revoke(&self, user_id: &str, id: &str) -> Result<()> {
        // Only the owner's own ids are in its set, so another user's id is ignored.
        if self.ids(user_id).await?.iter().any(|own| own == id) {
            self.remove(user_id, &[id.to_owned()]).await?;
        }
        Ok(())
    }

    async fn revoke_all(&self, user_id: &str, keep: Option<&str>) -> Result<()> {
        let ids: Vec<String> = self.ids(user_id).await?.into_iter().filter(|id| Some(id.as_str()) != keep).collect();
        self.remove(user_id, &ids).await
    }
}
