use oauth2::basic::BasicClient;
use oauth2::{
    AuthUrl, AuthorizationCode, ClientId, ClientSecret, CsrfToken, PkceCodeChallenge, PkceCodeVerifier, RedirectUrl,
    Scope, TokenResponse, TokenUrl,
};
use voltrs::prelude::*;

use super::profiles;
use crate::app::ResultExt;
use crate::auth::application::OAuthProfile;
use crate::config::{Config, OAuthCredentials};

/// A provider the app can sign in with.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    GitHub,
    Google,
    Discord,
}

impl Provider {
    pub const ALL: [Provider; 3] = [Provider::GitHub, Provider::Google, Provider::Discord];

    pub fn id(self) -> &'static str {
        match self {
            Self::GitHub => "github",
            Self::Google => "google",
            Self::Discord => "discord",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::GitHub => "GitHub",
            Self::Google => "Google",
            Self::Discord => "Discord",
        }
    }

    fn endpoints(self) -> (&'static str, &'static str) {
        match self {
            Self::GitHub => ("https://github.com/login/oauth/authorize", "https://github.com/login/oauth/access_token"),
            Self::Google => ("https://accounts.google.com/o/oauth2/v2/auth", "https://oauth2.googleapis.com/token"),
            Self::Discord => ("https://discord.com/oauth2/authorize", "https://discord.com/api/oauth2/token"),
        }
    }

    fn scopes(self) -> &'static [&'static str] {
        match self {
            Self::GitHub => &["read:user", "user:email"],
            Self::Google => &["openid", "email", "profile"],
            Self::Discord => &["identify", "email"],
        }
    }
}

/// A provider as listed on the sign-in page.
#[model]
pub struct ProviderInfo {
    pub id: String,
    pub name: String,
}

/// The authorization request in progress, kept in an encrypted cookie until the provider redirects back.
pub struct Authorization {
    pub url: String,
    pub state: String,
    pub verifier: String,
}

/// The providers with credentials in the environment.
pub struct OAuthProviders {
    enabled: Vec<(Provider, OAuthCredentials)>,
    app_url: String,
    http: oauth2::reqwest::Client,
}

impl OAuthProviders {
    pub fn new(config: &Config) -> Self {
        let credentials = [&config.github, &config.google, &config.discord];
        let enabled = Provider::ALL.into_iter().zip(credentials).filter_map(|(p, c)| Some((p, c.clone()?))).collect();
        // Redirects stay off: following them during the token exchange would open the server to SSRF.
        let http = oauth2::reqwest::ClientBuilder::new()
            .redirect(oauth2::reqwest::redirect::Policy::none())
            .user_agent("{{name}}")
            .build()
            .expect("the TLS backend is compiled in");
        Self { enabled, app_url: config.app_url.clone(), http }
    }

    pub fn list(&self) -> Vec<ProviderInfo> {
        self.enabled.iter().map(|(p, _)| ProviderInfo { id: p.id().into(), name: p.name().into() }).collect()
    }

    pub fn find(&self, id: &str) -> Option<Provider> {
        self.enabled.iter().map(|(p, _)| *p).find(|p| p.id() == id)
    }

    pub fn authorize(&self, provider: Provider) -> Result<Authorization> {
        let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
        let client = self.client(provider)?;
        let mut request = client.authorize_url(CsrfToken::new_random).set_pkce_challenge(challenge);
        for scope in provider.scopes() {
            request = request.add_scope(Scope::new((*scope).to_owned()));
        }
        let (url, state) = request.url();
        Ok(Authorization { url: url.into(), state: state.secret().clone(), verifier: verifier.secret().clone() })
    }

    /// Trades the code from the callback for an access token and reads the profile with it.
    pub async fn complete(&self, provider: Provider, code: String, verifier: String) -> Result<OAuthProfile> {
        let token = self
            .client(provider)?
            .exchange_code(AuthorizationCode::new(code))
            .set_pkce_verifier(PkceCodeVerifier::new(verifier))
            .request_async(&self.http)
            .await
            .map_err(|_| Error::bad_request("the provider refused the sign-in"))?;
        let access_token = token.access_token().secret();
        match provider {
            Provider::GitHub => profiles::github(&self.http, access_token).await,
            Provider::Google => profiles::google(&self.http, access_token).await,
            Provider::Discord => profiles::discord(&self.http, access_token).await,
        }
    }

    fn client(
        &self,
        provider: Provider,
    ) -> Result<
        BasicClient<
            oauth2::EndpointSet,
            oauth2::EndpointNotSet,
            oauth2::EndpointNotSet,
            oauth2::EndpointNotSet,
            oauth2::EndpointSet,
        >,
    > {
        let (_, credentials) = self.enabled.iter().find(|(p, _)| *p == provider).ok_or_else(|| Error::not_found())?;
        let (auth, token) = provider.endpoints();
        let redirect = format!("{}/auth/{}/callback", self.app_url, provider.id());
        Ok(BasicClient::new(ClientId::new(credentials.client_id.clone()))
            .set_client_secret(ClientSecret::new(credentials.client_secret.clone()))
            .set_auth_uri(AuthUrl::new(auth.into()).or_internal("invalid auth URL")?)
            .set_token_uri(TokenUrl::new(token.into()).or_internal("invalid token URL")?)
            .set_redirect_uri(RedirectUrl::new(redirect).or_internal("invalid APP_URL")?))
    }
}
