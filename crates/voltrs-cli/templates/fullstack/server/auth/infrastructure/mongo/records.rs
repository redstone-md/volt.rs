//! OAuth links, email tokens and sessions in MongoDB.

use async_trait::async_trait;
use futures_util::TryStreamExt;
use mongodb::bson::doc;
use mongodb::{Collection, Database};
use serde::{Deserialize, Serialize};
use voltrs::Result;

use crate::app::{ResultExt, now};
use crate::auth::domain::{
    AccountRepository, LinkedAccount, Session, SessionRepository, Token, TokenPurpose, TokenRepository,
};

#[derive(Serialize, Deserialize)]
struct AccountDoc {
    provider: String,
    provider_account_id: String,
    user_id: String,
    created_at: i64,
}

pub struct MongoAccounts {
    accounts: Collection<AccountDoc>,
}

impl MongoAccounts {
    pub fn new(db: &Database) -> Self {
        Self { accounts: db.collection("oauth_accounts") }
    }
}

impl From<AccountDoc> for LinkedAccount {
    fn from(doc: AccountDoc) -> Self {
        Self {
            provider: doc.provider,
            provider_account_id: doc.provider_account_id,
            user_id: doc.user_id,
            created_at: doc.created_at,
        }
    }
}

#[async_trait]
impl AccountRepository for MongoAccounts {
    async fn find(&self, provider: &str, provider_account_id: &str) -> Result<Option<LinkedAccount>> {
        let filter = doc! { "provider": provider, "provider_account_id": provider_account_id };
        Ok(self.accounts.find_one(filter).await.or_internal("cannot load the linked account")?.map(Into::into))
    }

    async fn link(&self, linked: &LinkedAccount) -> Result<()> {
        let doc = AccountDoc {
            provider: linked.provider.clone(),
            provider_account_id: linked.provider_account_id.clone(),
            user_id: linked.user_id.clone(),
            created_at: linked.created_at,
        };
        self.accounts.insert_one(doc).await.or_internal("cannot link the account")?;
        Ok(())
    }

    async fn for_user(&self, user_id: &str) -> Result<Vec<LinkedAccount>> {
        let docs: Vec<AccountDoc> = self
            .accounts
            .find(doc! { "user_id": user_id })
            .await
            .or_internal("cannot list linked accounts")?
            .try_collect()
            .await
            .or_internal("cannot list linked accounts")?;
        Ok(docs.into_iter().map(Into::into).collect())
    }

    async fn unlink(&self, user_id: &str, provider: &str) -> Result<()> {
        let filter = doc! { "user_id": user_id, "provider": provider };
        self.accounts.delete_many(filter).await.or_internal("cannot unlink the account")?;
        Ok(())
    }

    async fn delete_for_user(&self, user_id: &str) -> Result<()> {
        self.accounts.delete_many(doc! { "user_id": user_id }).await.or_internal("cannot delete linked accounts")?;
        Ok(())
    }
}

#[derive(Serialize, Deserialize)]
struct TokenDoc {
    #[serde(rename = "_id")]
    hash: String,
    user_id: String,
    purpose: String,
    expires_at: i64,
}

pub struct MongoTokens {
    tokens: Collection<TokenDoc>,
}

impl MongoTokens {
    pub fn new(db: &Database) -> Self {
        Self { tokens: db.collection("auth_tokens") }
    }
}

#[async_trait]
impl TokenRepository for MongoTokens {
    async fn store(&self, token: &Token) -> Result<()> {
        // One live token per purpose: a new email invalidates the link in the previous one.
        let previous = doc! { "user_id": &token.user_id, "purpose": token.purpose.as_str() };
        self.tokens.delete_many(previous).await.or_internal("cannot replace the token")?;
        let doc = TokenDoc {
            hash: token.hash.clone(),
            user_id: token.user_id.clone(),
            purpose: token.purpose.as_str().to_owned(),
            expires_at: token.expires_at,
        };
        self.tokens.insert_one(doc).await.or_internal("cannot store the token")?;
        Ok(())
    }

    async fn take(&self, hash: &str, purpose: TokenPurpose) -> Result<Option<Token>> {
        let filter = doc! { "_id": hash, "purpose": purpose.as_str() };
        let doc = self.tokens.find_one_and_delete(filter).await.or_internal("cannot read the token")?;
        Ok(doc.map(|doc| Token { hash: doc.hash, user_id: doc.user_id, purpose, expires_at: doc.expires_at }))
    }

    async fn delete_for_user(&self, user_id: &str) -> Result<()> {
        self.tokens.delete_many(doc! { "user_id": user_id }).await.or_internal("cannot delete tokens")?;
        Ok(())
    }
}

#[derive(Serialize, Deserialize)]
struct SessionDoc {
    #[serde(rename = "_id")]
    id: String,
    user_id: String,
    user_agent: String,
    created_at: i64,
    expires_at: i64,
}

impl From<SessionDoc> for Session {
    fn from(doc: SessionDoc) -> Self {
        Self {
            id: doc.id,
            user_id: doc.user_id,
            user_agent: doc.user_agent,
            created_at: doc.created_at,
            expires_at: doc.expires_at,
        }
    }
}

pub struct MongoSessions {
    sessions: Collection<SessionDoc>,
}

impl MongoSessions {
    pub fn new(db: &Database) -> Self {
        Self { sessions: db.collection("sessions") }
    }
}

#[async_trait]
impl SessionRepository for MongoSessions {
    async fn create(&self, session: &Session) -> Result<()> {
        self.sessions
            .delete_many(doc! { "expires_at": { "$lte": now() } })
            .await
            .or_internal("cannot sweep sessions")?;
        let doc = SessionDoc {
            id: session.id.clone(),
            user_id: session.user_id.clone(),
            user_agent: session.user_agent.clone(),
            created_at: session.created_at,
            expires_at: session.expires_at,
        };
        self.sessions.insert_one(doc).await.or_internal("cannot create the session")?;
        Ok(())
    }

    async fn get(&self, id: &str) -> Result<Option<Session>> {
        let filter = doc! { "_id": id, "expires_at": { "$gt": now() } };
        Ok(self.sessions.find_one(filter).await.or_internal("cannot load the session")?.map(Into::into))
    }

    async fn for_user(&self, user_id: &str) -> Result<Vec<Session>> {
        let docs: Vec<SessionDoc> = self
            .sessions
            .find(doc! { "user_id": user_id, "expires_at": { "$gt": now() } })
            .sort(doc! { "created_at": -1 })
            .await
            .or_internal("cannot list sessions")?
            .try_collect()
            .await
            .or_internal("cannot list sessions")?;
        Ok(docs.into_iter().map(Into::into).collect())
    }

    async fn revoke(&self, user_id: &str, id: &str) -> Result<()> {
        self.sessions.delete_one(doc! { "_id": id, "user_id": user_id }).await.or_internal("cannot revoke")?;
        Ok(())
    }

    async fn revoke_all(&self, user_id: &str, keep: Option<&str>) -> Result<()> {
        let filter = match keep {
            Some(keep) => doc! { "user_id": user_id, "_id": { "$ne": keep } },
            None => doc! { "user_id": user_id },
        };
        self.sessions.delete_many(filter).await.or_internal("cannot revoke sessions")?;
        Ok(())
    }
}
