use mongodb::bson::{Document, doc};
use mongodb::options::IndexOptions;
use mongodb::{Collection, IndexModel};
use voltrs::Error;

/// Maps a MongoDB error to a 500 and logs the cause.
pub fn mongo_error(error: mongodb::error::Error) -> Error {
    voltrs::log::error(&format!("mongodb error: {error}"));
    Error::internal("database error")
}

/// Creates an index on `keys`, unique when asked. Creating an existing index is a no-op in MongoDB.
pub async fn ensure_index<T: Send + Sync>(
    collection: &Collection<T>,
    keys: Document,
    unique: bool,
) -> voltrs::Result<()> {
    let options = IndexOptions::builder().unique(unique).build();
    collection.create_index(IndexModel::builder().keys(keys).options(options).build()).await.map_err(mongo_error)?;
    Ok(())
}

/// A case-insensitive "contains" filter value; the text is escaped so user input is never a pattern.
pub fn contains(text: &str) -> Document {
    doc! { "$regex": regex_escape(text.trim()), "$options": "i" }
}

fn regex_escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        if "\\^$.|?*+()[]{}".contains(c) {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}
