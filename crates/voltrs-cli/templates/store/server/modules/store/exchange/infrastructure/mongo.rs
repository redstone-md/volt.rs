use async_trait::async_trait;
use futures_util::TryStreamExt;
use mongodb::bson::doc;
use mongodb::{Collection, Database};
use voltrs::Result;
use voltrs::serde::{Deserialize, Serialize};

use crate::modules::store::exchange::domain::{ApiKey, ApiKeyRepository};
use crate::modules::store::shared::{ensure_index, mongo_error};

/// The stored form keeps the hash, which the domain type leaves out of its serialization.
#[derive(Serialize, Deserialize)]
#[serde(crate = "voltrs::serde")]
struct KeyDoc {
    #[serde(rename = "_id")]
    id: String,
    name: String,
    prefix: String,
    hash: String,
    created_at: i64,
    last_used_at: Option<i64>,
}

/// API keys in MongoDB.
pub struct MongoApiKeyRepository {
    keys: Collection<KeyDoc>,
}

impl MongoApiKeyRepository {
    pub fn new(db: &Database) -> Self {
        Self { keys: db.collection("store_api_keys") }
    }

    pub async fn ensure_indexes(&self) -> Result<()> {
        ensure_index(&self.keys, doc! { "prefix": 1 }, true).await
    }
}

fn key_from(d: KeyDoc) -> ApiKey {
    ApiKey {
        id: d.id,
        name: d.name,
        prefix: d.prefix,
        hash: d.hash,
        created_at: d.created_at,
        last_used_at: d.last_used_at,
    }
}

#[async_trait]
impl ApiKeyRepository for MongoApiKeyRepository {
    async fn list(&self) -> Result<Vec<ApiKey>> {
        let docs: Vec<KeyDoc> =
            self.keys.find(doc! {}).await.map_err(mongo_error)?.try_collect().await.map_err(mongo_error)?;
        Ok(docs.into_iter().map(key_from).collect())
    }

    async fn by_prefix(&self, prefix: &str) -> Result<Option<ApiKey>> {
        Ok(self.keys.find_one(doc! { "prefix": prefix }).await.map_err(mongo_error)?.map(key_from))
    }

    async fn insert(&self, key: &ApiKey) -> Result<()> {
        let document = KeyDoc {
            id: key.id.clone(),
            name: key.name.clone(),
            prefix: key.prefix.clone(),
            hash: key.hash.clone(),
            created_at: key.created_at,
            last_used_at: key.last_used_at,
        };
        self.keys.insert_one(document).await.map_err(mongo_error)?;
        Ok(())
    }

    async fn touch(&self, id: &str, at: i64) -> Result<()> {
        self.keys.update_one(doc! { "_id": id }, doc! { "$set": { "last_used_at": at } }).await.map_err(mongo_error)?;
        Ok(())
    }

    async fn delete(&self, id: &str) -> Result<()> {
        self.keys.delete_one(doc! { "_id": id }).await.map_err(mongo_error)?;
        Ok(())
    }
}
