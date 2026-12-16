use async_trait::async_trait;
use sea_orm::sea_query::Expr;
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, SqlErr, TransactionTrait};
use voltrs::{Error, Result};

use super::entities::{invitation, membership, team};
use crate::app::{ResultExt, now};
use crate::modules::teams::domain::{Invitation, MemberRole, Subscription, Team, TeamRepository};

pub struct SqlTeams {
    db: DatabaseConnection,
}

impl SqlTeams {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<team::Model> for Team {
    fn from(row: team::Model) -> Self {
        Self {
            id: row.id,
            name: row.name,
            slug: row.slug,
            subscription: Subscription {
                plan: row.plan,
                status: row.subscription_status,
                customer_id: row.customer_id,
                subscription_id: row.subscription_id,
                current_period_end: row.current_period_end,
            },
            created_at: row.created_at,
        }
    }
}

impl From<invitation::Model> for Invitation {
    fn from(row: invitation::Model) -> Self {
        Self {
            id: row.id,
            team_id: row.team_id,
            email: row.email,
            role: MemberRole::parse(&row.role),
            token_hash: row.token_hash,
            expires_at: row.expires_at,
        }
    }
}

#[async_trait]
impl TeamRepository for SqlTeams {
    async fn create(&self, created: &Team, owner: &str) -> Result<()> {
        let row = team::ActiveModel {
            id: Set(created.id.clone()),
            name: Set(created.name.clone()),
            slug: Set(created.slug.clone()),
            plan: Set(created.subscription.plan.clone()),
            subscription_status: Set(created.subscription.status.clone()),
            customer_id: Set(None),
            subscription_id: Set(None),
            current_period_end: Set(None),
            created_at: Set(created.created_at),
        };
        let member = membership::ActiveModel {
            team_id: Set(created.id.clone()),
            user_id: Set(owner.to_owned()),
            role: Set(MemberRole::Owner.as_str().to_owned()),
            joined_at: Set(created.created_at),
        };
        let tx = self.db.begin().await.or_internal("cannot start a transaction")?;
        match team::Entity::insert(row).exec(&tx).await {
            Ok(_) => {}
            Err(error) if matches!(error.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) => {
                return Err(Error::conflict("this team URL is taken"));
            }
            Err(error) => return Err(error).or_internal("cannot create the team"),
        }
        membership::Entity::insert(member).exec(&tx).await.or_internal("cannot add the owner")?;
        tx.commit().await.or_internal("cannot create the team")
    }

    async fn by_slug(&self, slug: &str) -> Result<Option<Team>> {
        let row = team::Entity::find().filter(team::Column::Slug.eq(slug)).one(&self.db).await;
        Ok(row.or_internal("cannot load the team")?.map(Team::from))
    }

    async fn by_customer(&self, customer_id: &str) -> Result<Option<Team>> {
        let row = team::Entity::find().filter(team::Column::CustomerId.eq(customer_id)).one(&self.db).await;
        Ok(row.or_internal("cannot load the team")?.map(Team::from))
    }

    async fn rename(&self, team_id: &str, name: &str) -> Result<()> {
        team::Entity::update_many()
            .col_expr(team::Column::Name, Expr::value(name))
            .filter(team::Column::Id.eq(team_id))
            .exec(&self.db)
            .await
            .or_internal("cannot rename the team")?;
        Ok(())
    }

    async fn delete(&self, team_id: &str) -> Result<()> {
        let tx = self.db.begin().await.or_internal("cannot start a transaction")?;
        let invitations = invitation::Entity::delete_many().filter(invitation::Column::TeamId.eq(team_id));
        invitations.exec(&tx).await.or_internal("cannot delete invitations")?;
        let members = membership::Entity::delete_many().filter(membership::Column::TeamId.eq(team_id));
        members.exec(&tx).await.or_internal("cannot delete members")?;
        team::Entity::delete_by_id(team_id).exec(&tx).await.or_internal("cannot delete the team")?;
        tx.commit().await.or_internal("cannot delete the team")
    }

    async fn set_subscription(&self, team_id: &str, subscription: &Subscription) -> Result<()> {
        team::Entity::update_many()
            .col_expr(team::Column::Plan, Expr::value(subscription.plan.clone()))
            .col_expr(team::Column::SubscriptionStatus, Expr::value(subscription.status.clone()))
            .col_expr(team::Column::CustomerId, Expr::value(subscription.customer_id.clone()))
            .col_expr(team::Column::SubscriptionId, Expr::value(subscription.subscription_id.clone()))
            .col_expr(team::Column::CurrentPeriodEnd, Expr::value(subscription.current_period_end))
            .filter(team::Column::Id.eq(team_id))
            .exec(&self.db)
            .await
            .or_internal("cannot save the subscription")?;
        Ok(())
    }

    async fn memberships(&self, user_id: &str) -> Result<Vec<(String, MemberRole)>> {
        let rows = membership::Entity::find()
            .filter(membership::Column::UserId.eq(user_id))
            .all(&self.db)
            .await
            .or_internal("cannot list teams")?;
        Ok(rows.into_iter().map(|row| (row.team_id, MemberRole::parse(&row.role))).collect())
    }

    async fn teams(&self, ids: &[String]) -> Result<Vec<Team>> {
        let rows = team::Entity::find()
            .filter(team::Column::Id.is_in(ids.iter().cloned()))
            .all(&self.db)
            .await
            .or_internal("cannot list teams")?;
        Ok(rows.into_iter().map(Team::from).collect())
    }

    async fn members(&self, team_id: &str) -> Result<Vec<(String, MemberRole, i64)>> {
        let rows = membership::Entity::find()
            .filter(membership::Column::TeamId.eq(team_id))
            .all(&self.db)
            .await
            .or_internal("cannot list members")?;
        Ok(rows.into_iter().map(|row| (row.user_id, MemberRole::parse(&row.role), row.joined_at)).collect())
    }

    async fn role(&self, team_id: &str, user_id: &str) -> Result<Option<MemberRole>> {
        let row = membership::Entity::find_by_id((team_id.to_owned(), user_id.to_owned()))
            .one(&self.db)
            .await
            .or_internal("cannot load the membership")?;
        Ok(row.map(|row| MemberRole::parse(&row.role)))
    }

    async fn add_member(&self, team_id: &str, user_id: &str, role: MemberRole) -> Result<()> {
        let row = membership::ActiveModel {
            team_id: Set(team_id.to_owned()),
            user_id: Set(user_id.to_owned()),
            role: Set(role.as_str().to_owned()),
            joined_at: Set(now()),
        };
        match membership::Entity::insert(row).exec(&self.db).await {
            Ok(_) => Ok(()),
            Err(error) if matches!(error.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) => Ok(()),
            Err(error) => Err(error).or_internal("cannot add the member"),
        }
    }

    async fn set_role(&self, team_id: &str, user_id: &str, role: MemberRole) -> Result<()> {
        membership::Entity::update_many()
            .col_expr(membership::Column::Role, Expr::value(role.as_str()))
            .filter(membership::Column::TeamId.eq(team_id))
            .filter(membership::Column::UserId.eq(user_id))
            .exec(&self.db)
            .await
            .or_internal("cannot change the role")?;
        Ok(())
    }

    async fn remove_member(&self, team_id: &str, user_id: &str) -> Result<()> {
        membership::Entity::delete_by_id((team_id.to_owned(), user_id.to_owned()))
            .exec(&self.db)
            .await
            .or_internal("cannot remove the member")?;
        Ok(())
    }

    async fn invite(&self, created: &Invitation) -> Result<()> {
        let row = invitation::ActiveModel {
            id: Set(created.id.clone()),
            team_id: Set(created.team_id.clone()),
            email: Set(created.email.clone()),
            role: Set(created.role.as_str().to_owned()),
            token_hash: Set(created.token_hash.clone()),
            expires_at: Set(created.expires_at),
        };
        invitation::Entity::insert(row).exec(&self.db).await.or_internal("cannot store the invitation")?;
        Ok(())
    }

    async fn invitations(&self, team_id: &str) -> Result<Vec<Invitation>> {
        let rows = invitation::Entity::find()
            .filter(invitation::Column::TeamId.eq(team_id))
            .filter(invitation::Column::ExpiresAt.gt(now()))
            .all(&self.db)
            .await
            .or_internal("cannot list invitations")?;
        Ok(rows.into_iter().map(Invitation::from).collect())
    }

    async fn invitation_by_token(&self, token_hash: &str) -> Result<Option<Invitation>> {
        let row = invitation::Entity::find()
            .filter(invitation::Column::TokenHash.eq(token_hash))
            .one(&self.db)
            .await
            .or_internal("cannot load the invitation")?;
        Ok(row.map(Invitation::from))
    }

    async fn delete_invitation(&self, id: &str) -> Result<()> {
        invitation::Entity::delete_by_id(id).exec(&self.db).await.or_internal("cannot delete the invitation")?;
        Ok(())
    }
}
