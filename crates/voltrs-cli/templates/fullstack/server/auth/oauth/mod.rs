//! Sign-in with GitHub, Google and Discord (OAuth 2.0 authorization code flow with PKCE).

mod profiles;
mod providers;
mod routes;

pub use providers::{OAuthProviders, ProviderInfo};
