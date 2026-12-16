use voltrs::prelude::*;

/// What a member may do in a team. Owners also manage billing and cannot be removed.
#[model]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[serde(rename_all = "lowercase")]
pub enum MemberRole {
    Member,
    Admin,
    Owner,
}

impl MemberRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Member => "member",
            Self::Admin => "admin",
            Self::Owner => "owner",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "owner" => Self::Owner,
            "admin" => Self::Admin,
            _ => Self::Member,
        }
    }
}

/// The paid plan of a team, kept in step with Stripe by the billing webhook.
#[model]
#[derive(Clone, Debug, Default)]
pub struct Subscription {
    /// A plan id from `billing::plans`, `free` without a subscription.
    pub plan: String,
    /// Stripe status: `active`, `trialing`, `past_due`, `canceled`…; empty on the free plan.
    pub status: String,
    pub customer_id: Option<String>,
    pub subscription_id: Option<String>,
    /// Unix seconds when the paid period ends.
    pub current_period_end: Option<i64>,
}

#[model]
#[derive(Clone, Debug)]
pub struct Team {
    pub id: String,
    pub name: String,
    /// URL name, unique: `/teams/<slug>`.
    pub slug: String,
    pub subscription: Subscription,
    pub created_at: i64,
}

/// A team as listed for one user, with that user's role.
#[model]
#[derive(Clone, Debug)]
pub struct TeamSummary {
    pub team: Team,
    pub role: MemberRole,
    pub members: u64,
}

#[model]
#[derive(Clone, Debug)]
pub struct Member {
    pub user_id: String,
    pub name: String,
    pub email: String,
    pub role: MemberRole,
    pub joined_at: i64,
}

/// A pending invitation; only the hash of its token is stored.
#[model]
#[derive(Clone, Debug)]
pub struct Invitation {
    pub id: String,
    pub team_id: String,
    pub email: String,
    pub role: MemberRole,
    #[serde(skip)]
    pub token_hash: String,
    pub expires_at: i64,
}
