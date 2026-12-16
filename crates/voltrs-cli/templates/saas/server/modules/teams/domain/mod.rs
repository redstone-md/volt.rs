//! Teams (workspaces), their members and invitations.

mod records;
mod repository;

pub use records::{Invitation, Member, MemberRole, Subscription, Team, TeamSummary};
pub use repository::TeamRepository;
