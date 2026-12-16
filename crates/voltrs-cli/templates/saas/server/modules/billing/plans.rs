//! The plans on sale. Prices live in Stripe; set each plan's price ids in `.env`.

use voltrs::prelude::*;

/// How often a paid plan is billed.
#[model]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Interval {
    Month,
    Year,
}

impl Interval {
    fn env_suffix(self) -> &'static str {
        match self {
            Self::Month => "MONTHLY",
            Self::Year => "YEARLY",
        }
    }
}

/// One plan. Edit `PLANS` to change what is sold; the pricing page and seat limits follow.
pub struct Plan {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// Prices in cents, for display only: Stripe charges what its price objects say.
    pub monthly: u32,
    pub yearly: u32,
    /// Members plus pending invitations a team on this plan may have.
    pub seats: u32,
    pub features: &'static [&'static str],
    pub highlighted: bool,
}

pub const FREE: &str = "free";

pub const PLANS: [Plan; 3] = [
    Plan {
        id: FREE,
        name: "Free",
        description: "For trying things out with a couple of teammates.",
        monthly: 0,
        yearly: 0,
        seats: 3,
        features: &["3 seats", "Email and OAuth sign-in", "Community support"],
        highlighted: false,
    },
    Plan {
        id: "pro",
        name: "Pro",
        description: "For small teams shipping every week.",
        monthly: 1900,
        yearly: 19000,
        seats: 10,
        features: &["10 seats", "Roles and invitations", "Billing portal", "Email support"],
        highlighted: true,
    },
    Plan {
        id: "business",
        name: "Business",
        description: "For organisations with many teams.",
        monthly: 4900,
        yearly: 49000,
        seats: 50,
        features: &["50 seats", "Everything in Pro", "Priority support", "Custom contracts"],
        highlighted: false,
    },
];

impl Plan {
    /// The plan with this id; unknown ids fall back to the free plan, so a removed plan never locks a team out.
    pub fn find(id: &str) -> &'static Plan {
        PLANS.iter().find(|plan| plan.id == id).unwrap_or(&PLANS[0])
    }

    pub fn exists(id: &str) -> bool {
        PLANS.iter().any(|plan| plan.id == id)
    }

    /// The Stripe price id from `STRIPE_PRICE_<PLAN>_<MONTHLY|YEARLY>`.
    pub fn price_id(&self, interval: Interval) -> Option<String> {
        let name = format!("STRIPE_PRICE_{}_{}", self.id.to_uppercase(), interval.env_suffix());
        std::env::var(name).ok().filter(|value| !value.trim().is_empty())
    }

    /// The plan a Stripe price belongs to.
    pub fn by_price(price_id: &str) -> Option<&'static Plan> {
        PLANS.iter().find(|plan| {
            [Interval::Month, Interval::Year].into_iter().any(|i| plan.price_id(i).as_deref() == Some(price_id))
        })
    }

    pub fn view(&self) -> PlanView {
        PlanView {
            id: self.id.into(),
            name: self.name.into(),
            description: self.description.into(),
            monthly: self.monthly,
            yearly: self.yearly,
            seats: self.seats,
            features: self.features.iter().map(|f| (*f).to_owned()).collect(),
            highlighted: self.highlighted,
        }
    }

    pub fn all() -> Vec<PlanView> {
        PLANS.iter().map(Plan::view).collect()
    }
}

/// A plan as the pricing and billing pages show it.
#[model]
pub struct PlanView {
    pub id: String,
    pub name: String,
    pub description: String,
    pub monthly: u32,
    pub yearly: u32,
    pub seats: u32,
    pub features: Vec<String>,
    pub highlighted: bool,
}
