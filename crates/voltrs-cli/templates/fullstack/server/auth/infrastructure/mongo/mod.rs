//! Auth repositories on MongoDB.

mod records;
mod users;

use mongodb::bson::doc;
use mongodb::{Database, IndexModel, options::IndexOptions};
use voltrs::Result;

use crate::app::ResultExt;

pub use records::{MongoAccounts, MongoSessions, MongoTokens};
pub use users::MongoUsers;

/// Unique emails and OAuth ids, and lookups by user; `createIndexes` is a no-op for indexes that exist.
pub async fn ensure_indexes(db: &Database) -> Result<()> {
    let unique = || Some(IndexOptions::builder().unique(true).build());
    let index = |keys, options| IndexModel::builder().keys(keys).options(options).build();
    let plans = [
        ("users", vec![index(doc! { "email": 1 }, unique()), index(doc! { "created_at": -1 }, None)]),
        (
            "oauth_accounts",
            vec![index(doc! { "provider": 1, "provider_account_id": 1 }, unique()), index(doc! { "user_id": 1 }, None)],
        ),
        ("auth_tokens", vec![index(doc! { "user_id": 1 }, None)]),
        ("sessions", vec![index(doc! { "user_id": 1 }, None)]),
    ];
    for (collection, indexes) in plans {
        db.collection::<mongodb::bson::Document>(collection)
            .create_indexes(indexes)
            .await
            .or_internal("cannot create MongoDB indexes")?;
    }
    Ok(())
}
