use std::sync::RwLock;

use voltrs::prelude::*;

/// A registered account, as shown to the signed-in user.
#[model]
#[derive(Clone)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub admin: bool,
}

struct Account {
    user: User,
    password_hash: String,
}

/// Accounts kept in memory. Swap for a database table in a real app; the API stays the same.
#[derive(Default)]
pub struct UserStore {
    accounts: RwLock<Vec<Account>>,
}

impl UserStore {
    /// Creates an account. The first account becomes the admin, so the template needs no seeded credentials.
    pub async fn register(&self, name: String, email: String, password: String) -> Result<User> {
        let password_hash = hash(password).await?;
        let mut accounts = self.accounts.write().map_err(|_| Error::internal("user store poisoned"))?;
        if accounts.iter().any(|a| a.user.email == email) {
            return Err(Error::validation([("email", "An account with this email already exists")]));
        }
        let user = User { id: accounts.len() as u64 + 1, name, email, admin: accounts.is_empty() };
        accounts.push(Account { user: user.clone(), password_hash });
        Ok(user)
    }

    /// Returns the user when the password matches. Unknown emails still pay for a hash, so timing does not
    /// reveal which emails exist.
    pub async fn authenticate(&self, email: &str, password: String) -> Result<Option<User>> {
        let found = self
            .accounts
            .read()
            .map_err(|_| Error::internal("user store poisoned"))?
            .iter()
            .find(|a| a.user.email == email)
            .map(|a| (a.user.clone(), a.password_hash.clone()));
        let (user, password_hash) = match found {
            Some((user, password_hash)) => (Some(user), password_hash),
            None => (None, hash(String::new()).await?),
        };
        let matches = verify(password, password_hash).await?;
        Ok(user.filter(|_| matches))
    }

    pub fn find(&self, id: u64) -> Result<Option<User>> {
        let accounts = self.accounts.read().map_err(|_| Error::internal("user store poisoned"))?;
        Ok(accounts.iter().find(|a| a.user.id == id).map(|a| a.user.clone()))
    }

    pub fn all(&self) -> Result<Vec<User>> {
        let accounts = self.accounts.read().map_err(|_| Error::internal("user store poisoned"))?;
        Ok(accounts.iter().map(|a| a.user.clone()).collect())
    }
}

// Argon2 takes tens of milliseconds of CPU on purpose; run it off the async workers.
async fn hash(password: String) -> Result<String> {
    tokio::task::spawn_blocking(move || password_auth::generate_hash(password))
        .await
        .map_err(|_| Error::internal("password hashing failed"))
}

async fn verify(password: String, hash: String) -> Result<bool> {
    tokio::task::spawn_blocking(move || password_auth::verify_password(password, &hash).is_ok())
        .await
        .map_err(|_| Error::internal("password check failed"))
}
