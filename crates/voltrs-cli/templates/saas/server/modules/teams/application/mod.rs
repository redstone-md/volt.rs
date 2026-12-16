//! Use cases of the teams module.

mod invitations;
mod service;

pub use invitations::InvitationService;
pub use service::{TeamAccess, TeamService};
