use async_trait::async_trait;
use sea_orm::sea_query::Expr;
use sea_orm::{
    ActiveValue::Set, ColumnTrait, Condition, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, SqlErr,
};
use voltrs::{Error, Result};

use super::entities::user;
use crate::app::ResultExt;
use crate::auth::domain::{Role, User, UserPage, UserRepository};

pub struct SqlUsers {
    db: DatabaseConnection,
}

impl SqlUsers {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    async fn update(&self, id: &str, column: user::Column, value: Expr) -> Result<()> {
        user::Entity::update_many()
            .col_expr(column, value)
            .filter(user::Column::Id.eq(id))
            .exec(&self.db)
            .await
            .or_internal("cannot update the user")?;
        Ok(())
    }
}

impl From<user::Model> for User {
    fn from(row: user::Model) -> Self {
        Self {
            id: row.id,
            name: row.name,
            email: row.email,
            email_verified: row.email_verified,
            image: row.image,
            role: Role::parse(&row.role),
            created_at: row.created_at,
        }
    }
}

#[async_trait]
impl UserRepository for SqlUsers {
    async fn create(&self, user: &User, password_hash: Option<&str>) -> Result<()> {
        let row = user::ActiveModel {
            id: Set(user.id.clone()),
            name: Set(user.name.clone()),
            email: Set(user.email.clone()),
            email_verified: Set(user.email_verified),
            image: Set(user.image.clone()),
            role: Set(user.role.as_str().to_owned()),
            password_hash: Set(password_hash.map(str::to_owned)),
            created_at: Set(user.created_at),
        };
        match user::Entity::insert(row).exec(&self.db).await {
            Ok(_) => Ok(()),
            Err(error) if matches!(error.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) => {
                Err(Error::conflict("an account with this email already exists"))
            }
            Err(error) => Err(error).or_internal("cannot create the user"),
        }
    }

    async fn by_id(&self, id: &str) -> Result<Option<User>> {
        let row = user::Entity::find_by_id(id).one(&self.db).await.or_internal("cannot load the user")?;
        Ok(row.map(User::from))
    }

    async fn by_email(&self, email: &str) -> Result<Option<User>> {
        let row = user::Entity::find()
            .filter(user::Column::Email.eq(email))
            .one(&self.db)
            .await
            .or_internal("cannot load the user")?;
        Ok(row.map(User::from))
    }

    async fn password_hash(&self, id: &str) -> Result<Option<String>> {
        let row = user::Entity::find_by_id(id).one(&self.db).await.or_internal("cannot load the user")?;
        Ok(row.and_then(|row| row.password_hash))
    }

    async fn set_password(&self, id: &str, hash: Option<&str>) -> Result<()> {
        self.update(id, user::Column::PasswordHash, Expr::value(hash.map(str::to_owned))).await
    }

    async fn update_profile(&self, id: &str, name: &str, image: Option<&str>) -> Result<()> {
        user::Entity::update_many()
            .col_expr(user::Column::Name, Expr::value(name))
            .col_expr(user::Column::Image, Expr::value(image.map(str::to_owned)))
            .filter(user::Column::Id.eq(id))
            .exec(&self.db)
            .await
            .or_internal("cannot update the profile")?;
        Ok(())
    }

    async fn mark_verified(&self, id: &str) -> Result<()> {
        self.update(id, user::Column::EmailVerified, Expr::value(true)).await
    }

    async fn set_role(&self, id: &str, role: Role) -> Result<()> {
        self.update(id, user::Column::Role, Expr::value(role.as_str())).await
    }

    async fn list(&self, query: &str, offset: u64, limit: u64) -> Result<UserPage> {
        let mut select = user::Entity::find();
        if !query.is_empty() {
            let pattern = format!("%{}%", query.replace(['%', '_'], ""));
            select = select.filter(
                Condition::any().add(user::Column::Name.like(&pattern)).add(user::Column::Email.like(&pattern)),
            );
        }
        let total = select.clone().count(&self.db).await.or_internal("cannot count users")?;
        let rows = select
            .order_by_desc(user::Column::CreatedAt)
            .offset(offset)
            .limit(limit)
            .all(&self.db)
            .await
            .or_internal("cannot list users")?;
        Ok(UserPage { users: rows.into_iter().map(User::from).collect(), total })
    }

    async fn count(&self) -> Result<u64> {
        user::Entity::find().count(&self.db).await.or_internal("cannot count users")
    }

    async fn delete(&self, id: &str) -> Result<()> {
        user::Entity::delete_by_id(id).exec(&self.db).await.or_internal("cannot delete the user")?;
        Ok(())
    }
}
