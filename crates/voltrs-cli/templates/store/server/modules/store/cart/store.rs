use std::time::Duration;

use async_trait::async_trait;
use voltrs::Result;

use super::Cart;
use crate::cache::Cache;

/// Carts live for 30 days after their last change.
const CART_TTL: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// Where carts are kept, by key: `guest:<id>` for visitors, `user:<id>` for signed-in customers.
#[async_trait]
pub trait CartStore: Send + Sync {
    async fn load(&self, key: &str) -> Result<Cart>;
    async fn save(&self, key: &str, cart: &Cart) -> Result<()>;
    async fn delete(&self, key: &str) -> Result<()>;
}

/// Carts in the app cache: Redis when it is configured, process memory otherwise.
pub struct CacheCartStore {
    cache: Cache,
}

impl CacheCartStore {
    pub fn new(cache: Cache) -> Self {
        Self { cache }
    }

    fn key(key: &str) -> String {
        format!("store:cart:{key}")
    }
}

#[async_trait]
impl CartStore for CacheCartStore {
    async fn load(&self, key: &str) -> Result<Cart> {
        let stored = self.cache.get(&Self::key(key)).await?;
        Ok(stored.and_then(|json| serde_json::from_str(&json).ok()).unwrap_or_default())
    }

    async fn save(&self, key: &str, cart: &Cart) -> Result<()> {
        if cart.items.is_empty() {
            return self.delete(key).await;
        }
        let json = serde_json::to_string(cart).map_err(|_| voltrs::Error::internal("cart encoding failed"))?;
        self.cache.set(&Self::key(key), &json, CART_TTL).await
    }

    async fn delete(&self, key: &str) -> Result<()> {
        self.cache.delete(&Self::key(key)).await
    }
}
