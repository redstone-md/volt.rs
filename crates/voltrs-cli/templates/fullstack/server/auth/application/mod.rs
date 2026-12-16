//! Use cases of the auth module, independent of HTTP.

mod accounts;
mod oauth;
mod recovery;
pub mod secrets;
mod sessions;
mod validation;

pub use accounts::AccountService;
pub use oauth::{OAuthLinker, OAuthProfile};
pub use recovery::RecoveryService;
pub use sessions::{SESSION_TTL, SessionService};
