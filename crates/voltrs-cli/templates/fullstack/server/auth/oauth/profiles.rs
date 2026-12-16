//! Reads the signed-in person from each provider's user API.

use oauth2::reqwest::Client;
use serde::Deserialize;
use voltrs::{Error, Result};

use crate::auth::application::OAuthProfile;

async fn fetch<T: for<'de> Deserialize<'de>>(http: &Client, url: &str, token: &str) -> Result<T> {
    let response = http.get(url).bearer_auth(token).header("accept", "application/json").send().await;
    let response = response.map_err(|_| Error::bad_request("the provider did not answer"))?;
    if !response.status().is_success() {
        return Err(Error::bad_request("the provider refused the profile request"));
    }
    response.json().await.map_err(|_| Error::bad_request("the provider sent an unexpected profile"))
}

#[derive(Deserialize)]
struct GitHubUser {
    id: u64,
    login: String,
    name: Option<String>,
    avatar_url: Option<String>,
}

#[derive(Deserialize)]
struct GitHubEmail {
    email: String,
    primary: bool,
    verified: bool,
}

pub async fn github(http: &Client, token: &str) -> Result<OAuthProfile> {
    let user: GitHubUser = fetch(http, "https://api.github.com/user", token).await?;
    // The profile's public email may be empty or unverified; the emails API says which one is confirmed.
    let emails: Vec<GitHubEmail> = fetch(http, "https://api.github.com/user/emails", token).await?;
    let primary = emails.into_iter().find(|e| e.primary && e.verified);
    Ok(OAuthProfile {
        provider: "github",
        id: user.id.to_string(),
        email_verified: primary.is_some(),
        email: primary.map(|e| e.email),
        name: user.name.filter(|n| !n.is_empty()).unwrap_or(user.login),
        image: user.avatar_url,
    })
}

#[derive(Deserialize)]
struct GoogleUser {
    sub: String,
    email: Option<String>,
    #[serde(default)]
    email_verified: bool,
    name: Option<String>,
    picture: Option<String>,
}

pub async fn google(http: &Client, token: &str) -> Result<OAuthProfile> {
    let user: GoogleUser = fetch(http, "https://openidconnect.googleapis.com/v1/userinfo", token).await?;
    Ok(OAuthProfile {
        provider: "google",
        name: user.name.clone().or_else(|| user.email.clone()).unwrap_or_else(|| "Google user".into()),
        id: user.sub,
        email: user.email,
        email_verified: user.email_verified,
        image: user.picture,
    })
}

#[derive(Deserialize)]
struct DiscordUser {
    id: String,
    username: String,
    global_name: Option<String>,
    email: Option<String>,
    #[serde(default)]
    verified: bool,
    avatar: Option<String>,
}

pub async fn discord(http: &Client, token: &str) -> Result<OAuthProfile> {
    let user: DiscordUser = fetch(http, "https://discord.com/api/users/@me", token).await?;
    Ok(OAuthProfile {
        provider: "discord",
        image: user.avatar.map(|hash| format!("https://cdn.discordapp.com/avatars/{}/{hash}.png", user.id)),
        id: user.id,
        email: user.email,
        email_verified: user.verified,
        name: user.global_name.unwrap_or(user.username),
    })
}
