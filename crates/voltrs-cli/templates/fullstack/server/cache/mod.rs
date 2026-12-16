//! Key-value cache with expiry: Redis when REDIS_URL is set, process memory otherwise.

use std::time::{Duration, Instant};

use moka::sync::Cache as MemoryStore;
use voltrs::Result;

#[cfg(feature = "redis")]
use crate::app::ResultExt;

/// Shared cache for rate limits, sessions and anything a module wants to keep for a while.
#[derive(Clone)]
pub enum Cache {
    Memory(MemoryStore<String, Entry>),
    #[cfg(feature = "redis")]
    Redis(redis::aio::ConnectionManager),
}

#[derive(Clone)]
pub struct Entry {
    value: String,
    expires: Instant,
}

/// Lets moka drop each entry at its own expiry.
struct PerEntryExpiry;

impl moka::Expiry<String, Entry> for PerEntryExpiry {
    fn expire_after_create(&self, _: &String, entry: &Entry, now: Instant) -> Option<Duration> {
        Some(entry.expires.saturating_duration_since(now))
    }

    fn expire_after_update(&self, _: &String, entry: &Entry, now: Instant, _: Option<Duration>) -> Option<Duration> {
        Some(entry.expires.saturating_duration_since(now))
    }
}

impl Cache {
    pub async fn connect(url: Option<&str>) -> Result<Self> {
        match url {
            #[cfg(feature = "redis")]
            Some(url) => {
                let client = redis::Client::open(url).or_internal("invalid REDIS_URL")?;
                Ok(Self::Redis(redis::aio::ConnectionManager::new(client).await.or_internal("cannot reach Redis")?))
            }
            #[cfg(not(feature = "redis"))]
            Some(_) => Err(voltrs::Error::internal("REDIS_URL is set, but this build has no `redis` feature")),
            None => Ok(Self::Memory(MemoryStore::builder().max_capacity(100_000).expire_after(PerEntryExpiry).build())),
        }
    }

    pub fn kind(&self) -> &'static str {
        match self {
            Self::Memory(_) => "memory",
            #[cfg(feature = "redis")]
            Self::Redis(_) => "redis",
        }
    }

    #[allow(dead_code, reason = "for feature modules; the auth module only counts hits")]
    pub async fn get(&self, key: &str) -> Result<Option<String>> {
        match self {
            Self::Memory(store) => Ok(store.get(key).filter(|e| e.expires > Instant::now()).map(|e| e.value)),
            #[cfg(feature = "redis")]
            Self::Redis(connection) => {
                redis::cmd("GET").arg(key).query_async(&mut connection.clone()).await.or_internal("cache read failed")
            }
        }
    }

    #[allow(dead_code, reason = "for feature modules; the auth module only counts hits")]
    pub async fn set(&self, key: &str, value: &str, ttl: Duration) -> Result<()> {
        match self {
            Self::Memory(store) => {
                store.insert(key.to_owned(), Entry { value: value.to_owned(), expires: Instant::now() + ttl });
                Ok(())
            }
            #[cfg(feature = "redis")]
            Self::Redis(connection) => redis::cmd("SET")
                .arg(key)
                .arg(value)
                .arg("EX")
                .arg(ttl.as_secs().max(1))
                .query_async(&mut connection.clone())
                .await
                .or_internal("cache write failed"),
        }
    }

    #[allow(dead_code, reason = "for feature modules; the auth module only counts hits")]
    pub async fn delete(&self, key: &str) -> Result<()> {
        match self {
            Self::Memory(store) => {
                store.invalidate(key);
                Ok(())
            }
            #[cfg(feature = "redis")]
            Self::Redis(connection) => {
                redis::cmd("DEL").arg(key).query_async(&mut connection.clone()).await.or_internal("cache delete failed")
            }
        }
    }

    /// Adds one to a counter that expires `window` after its first hit, and returns the new count.
    pub async fn hit(&self, key: &str, window: Duration) -> Result<u64> {
        match self {
            Self::Memory(store) => {
                let entry = store.entry(key.to_owned()).and_upsert_with(|current| match current {
                    Some(entry) if entry.value().expires > Instant::now() => {
                        let entry = entry.into_value();
                        let count = entry.value.parse::<u64>().unwrap_or(0) + 1;
                        Entry { value: count.to_string(), expires: entry.expires }
                    }
                    _ => Entry { value: "1".into(), expires: Instant::now() + window },
                });
                Ok(entry.into_value().value.parse().unwrap_or(1))
            }
            #[cfg(feature = "redis")]
            Self::Redis(connection) => {
                let mut connection = connection.clone();
                let (count,): (u64,) = redis::pipe()
                    .atomic()
                    .cmd("INCR")
                    .arg(key)
                    .cmd("EXPIRE")
                    .arg(key)
                    .arg(window.as_secs().max(1))
                    .arg("NX")
                    .ignore()
                    .query_async(&mut connection)
                    .await
                    .or_internal("cache counter failed")?;
                Ok(count)
            }
        }
    }
}
