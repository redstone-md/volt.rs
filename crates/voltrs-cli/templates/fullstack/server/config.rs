//! Settings read from the environment (`.env` files are loaded by `volt dev` and `volt start`).

use voltrs::{Error, Result};

/// OAuth app credentials of one provider, present only when both variables are set.
#[derive(Clone)]
pub struct OAuthCredentials {
    pub client_id: String,
    pub client_secret: String,
}

#[derive(Clone)]
pub struct Config {
    /// Public origin of the app, used in OAuth callbacks and links in emails.
    pub app_url: String,
    pub database_url: String,
    pub redis_url: Option<String>,
    /// `smtp://user:pass@host:587` or `smtps://…`; without it, emails are printed to the log.
    pub smtp_url: Option<String>,
    pub mail_from: String,
    pub github: Option<OAuthCredentials>,
    pub google: Option<OAuthCredentials>,
    pub discord: Option<OAuthCredentials>,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let port = var("PORT").unwrap_or_else(|| "3000".into());
        let app_url = var("APP_URL").unwrap_or_else(|| format!("http://localhost:{port}"));
        let database_url = var("DATABASE_URL")
            .or_else(default_database_url)
            .ok_or_else(|| Error::internal("set DATABASE_URL (sqlite://, postgres://, mysql:// or mongodb://)"))?;
        Ok(Self {
            app_url: app_url.trim_end_matches('/').to_owned(),
            database_url,
            redis_url: var("REDIS_URL"),
            smtp_url: var("SMTP_URL"),
            mail_from: var("MAIL_FROM").unwrap_or_else(|| "{{name}} <no-reply@localhost>".into()),
            github: credentials("GITHUB"),
            google: credentials("GOOGLE"),
            discord: credentials("DISCORD"),
        })
    }
}

/// A local SQLite file when that driver is compiled in, so `npm run dev` works with no setup.
fn default_database_url() -> Option<String> {
    cfg!(feature = "sqlite").then(|| "sqlite://data/app.db?mode=rwc".to_owned())
}

fn credentials(provider: &str) -> Option<OAuthCredentials> {
    Some(OAuthCredentials {
        client_id: var(&format!("{provider}_CLIENT_ID"))?,
        client_secret: var(&format!("{provider}_CLIENT_SECRET"))?,
    })
}

fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.trim().is_empty())
}
