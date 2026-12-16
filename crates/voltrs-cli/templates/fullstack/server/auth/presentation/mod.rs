//! HTTP side of the auth module: guards, actions, loaders and the session cookie.

mod actions;
mod admin;
mod cookie;
pub mod guards;
pub mod limits;
mod pages;
mod settings;

pub use cookie::{SessionCookie, local_path};
