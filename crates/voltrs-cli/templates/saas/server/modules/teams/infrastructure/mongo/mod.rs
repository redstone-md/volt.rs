//! The teams repository on MongoDB.

use async_trait::async_trait;
use futures_util::TryStreamExt;
use mongodb::bson::{Document, doc};
use mongodb::{Collection, Database, IndexModel, options::IndexOptions};
use serde::{Deserialize, Serialize};
use voltrs::{Error, Result};

use crate::app::{ResultExt, now};
use crate::modules::teams::domain::{Invitation, MemberRole, Subscription, Team, TeamRepository};

#[derive(Serialize, Deserialize)]
struct TeamDoc {
    #[serde(rename = "_id")]
    id: String,
    name: String,
    slug: String,
    subscription: Subscription,
    created_at: i64,
}

#[derive(Serialize, Deserialize)]
struct MemberDoc {
    team_id: String,
    user_id: String,
    role: String,
    joined_at: i64,
}

#[derive(Serialize, Deserialize)]
struct InvitationDoc {
    #[serde(rename = "_id")]
    id: String,
    team_id: String,
    email: String,
    role: String,
    token_hash: String,
    expires_at: i64,
}

impl From<TeamDoc> for Team {
    fn from(doc: TeamDoc) -> Self {
        Self { id: doc.id, name: doc.name, slug: doc.slug, subscription: doc.subscription, created_at: doc.created_at }
    }
}

impl From<InvitationDoc> for Invitation {
    fn from(doc: InvitationDoc) -> Self {
        Self {
            id: doc.id,
            team_id: doc.team_id,
            email: doc.email,
            role: MemberRole::parse(&doc.role),
            token_hash: doc.token_hash,
            expires_at: doc.expires_at,
        }
    }
}

pub struct MongoTeams {
    teams: Collection<TeamDoc>,
    members: Collection<MemberDoc>,
    invitations: Collection<InvitationDoc>,
}

impl MongoTeams {
    pub fn new(db: &Database) -> Self {
        Self {
            teams: db.collection("teams"),
            members: db.collection("team_members"),
            invitations: db.collection("team_invitations"),
        }
    }

    async fn all<T: Send + Sync + for<'de> Deserialize<'de>>(
        collection: &Collection<T>,
        filter: Document,
    ) -> Result<Vec<T>> {
        let cursor = collection.find(filter).await.or_internal("cannot query teams")?;
        cursor.try_collect().await.or_internal("cannot query teams")
    }
}

/// Unique slugs and memberships, and lookups by member and Stripe customer.
pub async fn ensure_indexes(db: &Database) -> Result<()> {
    let unique = || Some(IndexOptions::builder().unique(true).build());
    let index = |keys, options| IndexModel::builder().keys(keys).options(options).build();
    let plans = [
        ("teams", vec![index(doc! { "slug": 1 }, unique()), index(doc! { "subscription.customerId": 1 }, None)]),
        (
            "team_members",
            vec![index(doc! { "team_id": 1, "user_id": 1 }, unique()), index(doc! { "user_id": 1 }, None)],
        ),
        ("team_invitations", vec![index(doc! { "token_hash": 1 }, unique()), index(doc! { "team_id": 1 }, None)]),
    ];
    for (collection, indexes) in plans {
        db.collection::<Document>(collection).create_indexes(indexes).await.or_internal("cannot create indexes")?;
    }
    Ok(())
}

#[async_trait]
impl TeamRepository for MongoTeams {
    async fn create(&self, team: &Team, owner: &str) -> Result<()> {
        let doc = TeamDoc {
            id: team.id.clone(),
            name: team.name.clone(),
            slug: team.slug.clone(),
            subscription: team.subscription.clone(),
            created_at: team.created_at,
        };
        if let Err(error) = self.teams.insert_one(doc).await {
            return match &*error.kind {
                mongodb::error::ErrorKind::Write(mongodb::error::WriteFailure::WriteError(e)) if e.code == 11000 => {
                    Err(Error::conflict("this team URL is taken"))
                }
                _ => Err(error).or_internal("cannot create the team"),
            };
        }
        self.add_member(&team.id, owner, MemberRole::Owner).await
    }

    async fn by_slug(&self, slug: &str) -> Result<Option<Team>> {
        Ok(self.teams.find_one(doc! { "slug": slug }).await.or_internal("cannot load the team")?.map(Into::into))
    }

    async fn by_customer(&self, customer_id: &str) -> Result<Option<Team>> {
        let filter = doc! { "subscription.customerId": customer_id };
        Ok(self.teams.find_one(filter).await.or_internal("cannot load the team")?.map(Into::into))
    }

    async fn rename(&self, team_id: &str, name: &str) -> Result<()> {
        let update = doc! { "$set": { "name": name } };
        self.teams.update_one(doc! { "_id": team_id }, update).await.or_internal("cannot rename the team")?;
        Ok(())
    }

    async fn delete(&self, team_id: &str) -> Result<()> {
        self.invitations.delete_many(doc! { "team_id": team_id }).await.or_internal("cannot delete invitations")?;
        self.members.delete_many(doc! { "team_id": team_id }).await.or_internal("cannot delete members")?;
        self.teams.delete_one(doc! { "_id": team_id }).await.or_internal("cannot delete the team")?;
        Ok(())
    }

    async fn set_subscription(&self, team_id: &str, subscription: &Subscription) -> Result<()> {
        let value = mongodb::bson::to_bson(subscription).or_internal("cannot encode the subscription")?;
        let update = doc! { "$set": { "subscription": value } };
        self.teams.update_one(doc! { "_id": team_id }, update).await.or_internal("cannot save the subscription")?;
        Ok(())
    }

    async fn memberships(&self, user_id: &str) -> Result<Vec<(String, MemberRole)>> {
        let docs = Self::all(&self.members, doc! { "user_id": user_id }).await?;
        Ok(docs.into_iter().map(|doc| (doc.team_id, MemberRole::parse(&doc.role))).collect())
    }

    async fn teams(&self, ids: &[String]) -> Result<Vec<Team>> {
        Ok(Self::all(&self.teams, doc! { "_id": { "$in": ids } }).await?.into_iter().map(Into::into).collect())
    }

    async fn members(&self, team_id: &str) -> Result<Vec<(String, MemberRole, i64)>> {
        let docs = Self::all(&self.members, doc! { "team_id": team_id }).await?;
        Ok(docs.into_iter().map(|doc| (doc.user_id, MemberRole::parse(&doc.role), doc.joined_at)).collect())
    }

    async fn role(&self, team_id: &str, user_id: &str) -> Result<Option<MemberRole>> {
        let doc = self.members.find_one(doc! { "team_id": team_id, "user_id": user_id }).await;
        Ok(doc.or_internal("cannot load the membership")?.map(|doc| MemberRole::parse(&doc.role)))
    }

    async fn add_member(&self, team_id: &str, user_id: &str, role: MemberRole) -> Result<()> {
        // An upsert keeps adding an existing member harmless, as in SQL.
        let filter = doc! { "team_id": team_id, "user_id": user_id };
        let update = doc! { "$setOnInsert": { "role": role.as_str(), "joined_at": now() } };
        self.members.update_one(filter, update).upsert(true).await.or_internal("cannot add the member")?;
        Ok(())
    }

    async fn set_role(&self, team_id: &str, user_id: &str, role: MemberRole) -> Result<()> {
        let filter = doc! { "team_id": team_id, "user_id": user_id };
        self.members
            .update_one(filter, doc! { "$set": { "role": role.as_str() } })
            .await
            .or_internal("cannot change")?;
        Ok(())
    }

    async fn remove_member(&self, team_id: &str, user_id: &str) -> Result<()> {
        let filter = doc! { "team_id": team_id, "user_id": user_id };
        self.members.delete_one(filter).await.or_internal("cannot remove the member")?;
        Ok(())
    }

    async fn invite(&self, invitation: &Invitation) -> Result<()> {
        let doc = InvitationDoc {
            id: invitation.id.clone(),
            team_id: invitation.team_id.clone(),
            email: invitation.email.clone(),
            role: invitation.role.as_str().to_owned(),
            token_hash: invitation.token_hash.clone(),
            expires_at: invitation.expires_at,
        };
        self.invitations.insert_one(doc).await.or_internal("cannot store the invitation")?;
        Ok(())
    }

    async fn invitations(&self, team_id: &str) -> Result<Vec<Invitation>> {
        let filter = doc! { "team_id": team_id, "expires_at": { "$gt": now() } };
        Ok(Self::all(&self.invitations, filter).await?.into_iter().map(Into::into).collect())
    }

    async fn invitation_by_token(&self, token_hash: &str) -> Result<Option<Invitation>> {
        let doc = self.invitations.find_one(doc! { "token_hash": token_hash }).await;
        Ok(doc.or_internal("cannot load the invitation")?.map(Into::into))
    }

    async fn delete_invitation(&self, id: &str) -> Result<()> {
        self.invitations.delete_one(doc! { "_id": id }).await.or_internal("cannot delete the invitation")?;
        Ok(())
    }
}
