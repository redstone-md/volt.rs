//! OAuth links, email tokens and sessions in SQL.

use async_trait::async_trait;
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};
use voltrs::Result;

use super::entities::{account, session, token};
use crate::app::{ResultExt, now};
use crate::auth::domain::{
    AccountRepository, LinkedAccount, Session, SessionRepository, Token, TokenPurpose, TokenRepository,
};

pub struct SqlAccounts {
    db: DatabaseConnection,
}

impl SqlAccounts {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<account::Model> for LinkedAccount {
    fn from(row: account::Model) -> Self {
        Self {
            provider: row.provider,
            provider_account_id: row.provider_account_id,
            user_id: row.user_id,
            created_at: row.created_at,
        }
    }
}

#[async_trait]
impl AccountRepository for SqlAccounts {
    async fn find(&self, provider: &str, provider_account_id: &str) -> Result<Option<LinkedAccount>> {
        let row = account::Entity::find_by_id((provider.to_owned(), provider_account_id.to_owned()))
            .one(&self.db)
            .await
            .or_internal("cannot load the linked account")?;
        Ok(row.map(LinkedAccount::from))
    }

    async fn link(&self, linked: &LinkedAccount) -> Result<()> {
        let row = account::ActiveModel {
            provider: Set(linked.provider.clone()),
            provider_account_id: Set(linked.provider_account_id.clone()),
            user_id: Set(linked.user_id.clone()),
            created_at: Set(linked.created_at),
        };
        account::Entity::insert(row).exec(&self.db).await.or_internal("cannot link the account")?;
        Ok(())
    }

    async fn for_user(&self, user_id: &str) -> Result<Vec<LinkedAccount>> {
        let rows = account::Entity::find()
            .filter(account::Column::UserId.eq(user_id))
            .all(&self.db)
            .await
            .or_internal("cannot list linked accounts")?;
        Ok(rows.into_iter().map(LinkedAccount::from).collect())
    }

    async fn unlink(&self, user_id: &str, provider: &str) -> Result<()> {
        account::Entity::delete_many()
            .filter(account::Column::UserId.eq(user_id))
            .filter(account::Column::Provider.eq(provider))
            .exec(&self.db)
            .await
            .or_internal("cannot unlink the account")?;
        Ok(())
    }

    async fn delete_for_user(&self, user_id: &str) -> Result<()> {
        account::Entity::delete_many()
            .filter(account::Column::UserId.eq(user_id))
            .exec(&self.db)
            .await
            .or_internal("cannot delete linked accounts")?;
        Ok(())
    }
}

pub struct SqlTokens {
    db: DatabaseConnection,
}

impl SqlTokens {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl TokenRepository for SqlTokens {
    async fn store(&self, stored: &Token) -> Result<()> {
        // One live token per purpose: a new email invalidates the link in the previous one.
        token::Entity::delete_many()
            .filter(token::Column::UserId.eq(&stored.user_id))
            .filter(token::Column::Purpose.eq(stored.purpose.as_str()))
            .exec(&self.db)
            .await
            .or_internal("cannot replace the token")?;
        let row = token::ActiveModel {
            hash: Set(stored.hash.clone()),
            user_id: Set(stored.user_id.clone()),
            purpose: Set(stored.purpose.as_str().to_owned()),
            expires_at: Set(stored.expires_at),
        };
        token::Entity::insert(row).exec(&self.db).await.or_internal("cannot store the token")?;
        Ok(())
    }

    async fn take(&self, hash: &str, purpose: TokenPurpose) -> Result<Option<Token>> {
        let row = token::Entity::find_by_id(hash)
            .filter(token::Column::Purpose.eq(purpose.as_str()))
            .one(&self.db)
            .await
            .or_internal("cannot read the token")?;
        let Some(row) = row else { return Ok(None) };
        // Only the request that actually deletes the row may use it, so a link works once even under a race.
        let deleted = token::Entity::delete_by_id(hash).exec(&self.db).await.or_internal("cannot use the token")?;
        Ok((deleted.rows_affected == 1).then(|| Token {
            hash: row.hash,
            user_id: row.user_id,
            purpose,
            expires_at: row.expires_at,
        }))
    }

    async fn delete_for_user(&self, user_id: &str) -> Result<()> {
        token::Entity::delete_many()
            .filter(token::Column::UserId.eq(user_id))
            .exec(&self.db)
            .await
            .or_internal("cannot delete tokens")?;
        Ok(())
    }
}

pub struct SqlSessions {
    db: DatabaseConnection,
}

impl SqlSessions {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<session::Model> for Session {
    fn from(row: session::Model) -> Self {
        Self {
            id: row.id,
            user_id: row.user_id,
            user_agent: row.user_agent,
            created_at: row.created_at,
            expires_at: row.expires_at,
        }
    }
}

#[async_trait]
impl SessionRepository for SqlSessions {
    async fn create(&self, created: &Session) -> Result<()> {
        // Expired sessions are swept on each sign-in instead of by a background job.
        session::Entity::delete_many()
            .filter(session::Column::ExpiresAt.lte(now()))
            .exec(&self.db)
            .await
            .or_internal("cannot sweep sessions")?;
        let row = session::ActiveModel {
            id: Set(created.id.clone()),
            user_id: Set(created.user_id.clone()),
            user_agent: Set(created.user_agent.clone()),
            created_at: Set(created.created_at),
            expires_at: Set(created.expires_at),
        };
        session::Entity::insert(row).exec(&self.db).await.or_internal("cannot create the session")?;
        Ok(())
    }

    async fn get(&self, id: &str) -> Result<Option<Session>> {
        let row = session::Entity::find_by_id(id)
            .filter(session::Column::ExpiresAt.gt(now()))
            .one(&self.db)
            .await
            .or_internal("cannot load the session")?;
        Ok(row.map(Session::from))
    }

    async fn for_user(&self, user_id: &str) -> Result<Vec<Session>> {
        let rows = session::Entity::find()
            .filter(session::Column::UserId.eq(user_id))
            .filter(session::Column::ExpiresAt.gt(now()))
            .order_by_desc(session::Column::CreatedAt)
            .all(&self.db)
            .await
            .or_internal("cannot list sessions")?;
        Ok(rows.into_iter().map(Session::from).collect())
    }

    async fn revoke(&self, user_id: &str, id: &str) -> Result<()> {
        session::Entity::delete_many()
            .filter(session::Column::Id.eq(id))
            .filter(session::Column::UserId.eq(user_id))
            .exec(&self.db)
            .await
            .or_internal("cannot revoke the session")?;
        Ok(())
    }

    async fn revoke_all(&self, user_id: &str, keep: Option<&str>) -> Result<()> {
        let mut delete = session::Entity::delete_many().filter(session::Column::UserId.eq(user_id));
        if let Some(keep) = keep {
            delete = delete.filter(session::Column::Id.ne(keep));
        }
        delete.exec(&self.db).await.or_internal("cannot revoke sessions")?;
        Ok(())
    }
}
