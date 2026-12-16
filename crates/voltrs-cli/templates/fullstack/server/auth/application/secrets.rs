//! Password hashes and random tokens.

use sha2::{Digest, Sha256};
use voltrs::{Error, Result};

/// Argon2 takes tens of milliseconds of CPU on purpose; it runs off the async workers.
pub async fn hash_password(password: String) -> Result<String> {
    tokio::task::spawn_blocking(move || password_auth::generate_hash(password))
        .await
        .map_err(|_| Error::internal("password hashing failed"))
}

pub async fn verify_password(password: String, hash: String) -> Result<bool> {
    tokio::task::spawn_blocking(move || password_auth::verify_password(password, &hash).is_ok())
        .await
        .map_err(|_| Error::internal("password check failed"))
}

/// 244 random bits, safe to put in a link or a cookie.
pub fn random_token() -> String {
    format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple())
}

/// What is stored in place of a token: a leaked table cannot be replayed.
pub fn digest(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}
