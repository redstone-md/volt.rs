use async_trait::async_trait;
use voltrs::prelude::*;

/// A key for the exchange protocol. Only a hash of the secret is stored; the full key is shown once.
#[model]
#[derive(Clone, Debug)]
pub struct ApiKey {
    pub id: String,
    pub name: String,
    /// Public part of the key, used to find it without scanning hashes.
    pub prefix: String,
    #[serde(skip)]
    pub hash: String,
    /// Unix seconds.
    pub created_at: i64,
    pub last_used_at: Option<i64>,
}

#[async_trait]
pub trait ApiKeyRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<ApiKey>>;
    async fn by_prefix(&self, prefix: &str) -> Result<Option<ApiKey>>;
    async fn insert(&self, key: &ApiKey) -> Result<()>;
    async fn touch(&self, id: &str, at: i64) -> Result<()>;
    async fn delete(&self, id: &str) -> Result<()>;
}
