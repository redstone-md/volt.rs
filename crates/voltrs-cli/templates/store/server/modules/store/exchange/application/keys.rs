use std::sync::Arc;
use std::time::Duration;

use sha2::{Digest, Sha256};
use voltrs::prelude::*;

use crate::cache::Cache;
use crate::modules::store::exchange::domain::{ApiKey, ApiKeyRepository};
use crate::modules::store::shared::{new_id, now};

/// A key right after creation: the only time its secret is visible.
#[model]
pub struct CreatedKey {
    pub key: ApiKey,
    pub secret: String,
}

/// Exchange API keys look like `vsk_<prefix>_<secret>`. The prefix finds the key, the SHA-256 of the whole string
/// proves it. Keys are long random strings, so a fast hash is enough; passwords would need Argon2.
#[derive(Clone)]
pub struct ApiKeyService {
    repo: Arc<dyn ApiKeyRepository>,
    /// Sessions of clients such as 1C that authenticate once and then send a cookie.
    sessions: Cache,
}

/// How long an exchange session from `checkauth` stays valid.
const SESSION_TTL: Duration = Duration::from_secs(60 * 60);

impl ApiKeyService {
    pub fn new(repo: Arc<dyn ApiKeyRepository>, sessions: Cache) -> Self {
        Self { repo, sessions }
    }

    /// Starts a session for `key` and returns its token.
    pub async fn start_session(&self, key: &ApiKey) -> Result<String> {
        let token = new_id();
        let json = serde_json::to_string(key).map_err(|_| Error::internal("session encoding failed"))?;
        self.sessions.set(&format!("store:exchange:{token}"), &json, SESSION_TTL).await?;
        Ok(token)
    }

    /// The key a session token was started with, while the session lasts.
    pub async fn session(&self, token: &str) -> Result<Option<ApiKey>> {
        let Some(json) = self.sessions.get(&format!("store:exchange:{token}")).await? else { return Ok(None) };
        Ok(serde_json::from_str(&json).ok())
    }

    pub async fn list(&self) -> Result<Vec<ApiKey>> {
        let mut keys = self.repo.list().await?;
        keys.sort_by_key(|k| std::cmp::Reverse(k.created_at));
        Ok(keys)
    }

    pub async fn create(&self, name: &str) -> Result<CreatedKey> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 80 {
            return Err(Error::validation([("name", "Enter a name of up to 80 characters")]));
        }
        let prefix = new_id()[24..].to_owned();
        let secret = format!("vsk_{prefix}_{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple());
        let key = ApiKey {
            id: new_id(),
            name: name.to_owned(),
            prefix,
            hash: Self::hash(&secret),
            created_at: now(),
            last_used_at: None,
        };
        self.repo.insert(&key).await?;
        Ok(CreatedKey { key, secret })
    }

    pub async fn revoke(&self, id: &str) -> Result<()> {
        self.repo.delete(id).await
    }

    /// Returns the key a secret belongs to and records its use.
    pub async fn verify(&self, secret: &str) -> Result<ApiKey> {
        let invalid = || Error::unauthorized("invalid api key");
        let prefix =
            secret.strip_prefix("vsk_").and_then(|rest| rest.split_once('_')).map(|(p, _)| p).ok_or_else(invalid)?;
        let key = self.repo.by_prefix(prefix).await?.ok_or_else(invalid)?;
        let expected = Self::hash(secret);
        // Constant-time comparison, so response timing does not reveal how much of the hash matched.
        let same = expected.len() == key.hash.len()
            && expected.bytes().zip(key.hash.bytes()).fold(0u8, |acc, (a, b)| acc | (a ^ b)) == 0;
        if !same {
            return Err(invalid());
        }
        self.repo.touch(&key.id, now()).await?;
        Ok(key)
    }

    fn hash(secret: &str) -> String {
        hex::encode(Sha256::digest(secret.as_bytes()))
    }
}
