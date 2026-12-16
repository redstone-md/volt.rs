mod account;
mod auth;

use voltrs::prelude::*;

use auth::sessions::SessionStore;
use auth::users::UserStore;

#[get("/api/health")]
async fn health() -> Json<Value> {
    Json(json!({ "ok": true }))
}

/// Private cookies are encrypted with a key derived from `VOLT_SECRET`. `volt dev` falls back to a random key,
/// a production build would fail every sign-in without it, so it refuses to start instead.
async fn require_secret(_: AppHandle) -> Result<()> {
    let set = std::env::var("VOLT_SECRET").is_ok_and(|secret| secret.len() >= 32);
    if set || cfg!(debug_assertions) { Ok(()) } else { Err(Error::internal("set VOLT_SECRET to 32 or more bytes")) }
}

fn main() {
    App::new().state(UserStore::default()).state(SessionStore::default()).on_start(require_secret).run();
}
