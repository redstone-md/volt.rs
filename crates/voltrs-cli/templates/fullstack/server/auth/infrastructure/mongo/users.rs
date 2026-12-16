use async_trait::async_trait;
use futures_util::TryStreamExt;
use mongodb::bson::{Bson, doc};
use mongodb::error::{ErrorKind, WriteFailure};
use mongodb::{Collection, Database};
use serde::{Deserialize, Serialize};
use voltrs::{Error, Result};

use crate::app::ResultExt;
use crate::auth::domain::{Role, User, UserPage, UserRepository};

#[derive(Serialize, Deserialize)]
pub(super) struct UserDoc {
    #[serde(rename = "_id")]
    id: String,
    name: String,
    email: String,
    email_verified: bool,
    image: Option<String>,
    role: String,
    password_hash: Option<String>,
    created_at: i64,
}

impl From<UserDoc> for User {
    fn from(doc: UserDoc) -> Self {
        Self {
            id: doc.id,
            name: doc.name,
            email: doc.email,
            email_verified: doc.email_verified,
            image: doc.image,
            role: Role::parse(&doc.role),
            created_at: doc.created_at,
        }
    }
}

pub struct MongoUsers {
    users: Collection<UserDoc>,
}

impl MongoUsers {
    pub fn new(db: &Database) -> Self {
        Self { users: db.collection("users") }
    }

    async fn set(&self, id: &str, field: &str, value: impl Into<Bson>) -> Result<()> {
        self.users
            .update_one(doc! { "_id": id }, doc! { "$set": { field: value.into() } })
            .await
            .or_internal("cannot update the user")?;
        Ok(())
    }
}

#[async_trait]
impl UserRepository for MongoUsers {
    async fn create(&self, user: &User, password_hash: Option<&str>) -> Result<()> {
        let doc = UserDoc {
            id: user.id.clone(),
            name: user.name.clone(),
            email: user.email.clone(),
            email_verified: user.email_verified,
            image: user.image.clone(),
            role: user.role.as_str().to_owned(),
            password_hash: password_hash.map(str::to_owned),
            created_at: user.created_at,
        };
        match self.users.insert_one(doc).await {
            Ok(_) => Ok(()),
            Err(error) if is_duplicate(&error) => Err(Error::conflict("an account with this email already exists")),
            Err(error) => Err(error).or_internal("cannot create the user"),
        }
    }

    async fn by_id(&self, id: &str) -> Result<Option<User>> {
        Ok(self.users.find_one(doc! { "_id": id }).await.or_internal("cannot load the user")?.map(User::from))
    }

    async fn by_email(&self, email: &str) -> Result<Option<User>> {
        Ok(self.users.find_one(doc! { "email": email }).await.or_internal("cannot load the user")?.map(User::from))
    }

    async fn password_hash(&self, id: &str) -> Result<Option<String>> {
        let doc = self.users.find_one(doc! { "_id": id }).await.or_internal("cannot load the user")?;
        Ok(doc.and_then(|doc| doc.password_hash))
    }

    async fn set_password(&self, id: &str, hash: Option<&str>) -> Result<()> {
        self.set(id, "password_hash", hash.map(str::to_owned)).await
    }

    async fn update_profile(&self, id: &str, name: &str, image: Option<&str>) -> Result<()> {
        self.users
            .update_one(doc! { "_id": id }, doc! { "$set": { "name": name, "image": image } })
            .await
            .or_internal("cannot update the profile")?;
        Ok(())
    }

    async fn mark_verified(&self, id: &str) -> Result<()> {
        self.set(id, "email_verified", true).await
    }

    async fn set_role(&self, id: &str, role: Role) -> Result<()> {
        self.set(id, "role", role.as_str()).await
    }

    async fn list(&self, query: &str, offset: u64, limit: u64) -> Result<UserPage> {
        let filter = if query.is_empty() {
            doc! {}
        } else {
            let pattern = regex::escape(query);
            doc! { "$or": [
                { "name": { "$regex": &pattern, "$options": "i" } },
                { "email": { "$regex": &pattern, "$options": "i" } },
            ] }
        };
        let total = self.users.count_documents(filter.clone()).await.or_internal("cannot count users")?;
        let docs: Vec<UserDoc> = self
            .users
            .find(filter)
            .sort(doc! { "created_at": -1 })
            .skip(offset)
            .limit(limit as i64)
            .await
            .or_internal("cannot list users")?
            .try_collect()
            .await
            .or_internal("cannot list users")?;
        Ok(UserPage { users: docs.into_iter().map(User::from).collect(), total })
    }

    async fn count(&self) -> Result<u64> {
        self.users.count_documents(doc! {}).await.or_internal("cannot count users")
    }

    async fn delete(&self, id: &str) -> Result<()> {
        self.users.delete_one(doc! { "_id": id }).await.or_internal("cannot delete the user")?;
        Ok(())
    }
}

/// MongoDB reports a unique index violation as write error 11000.
pub(super) fn is_duplicate(error: &mongodb::error::Error) -> bool {
    matches!(&*error.kind, ErrorKind::Write(WriteFailure::WriteError(failure)) if failure.code == 11000)
}
