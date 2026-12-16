//! `/auth/<provider>` starts a sign-in, `/auth/<provider>/callback` finishes it.

use serde::{Deserialize, Serialize};
use voltrs::prelude::*;
use voltrs::serde_json;

use crate::app::ResultExt;
use crate::auth::Auth;
use crate::auth::presentation::SessionCookie;
use crate::auth::presentation::guards::resolve;

const PENDING_COOKIE: &str = "oauth_pending";

/// The authorization in progress; the encrypted cookie binds the callback to the browser that started it.
#[derive(Serialize, Deserialize)]
struct Pending {
    provider: String,
    state: String,
    verifier: String,
    next: String,
    /// Linking a provider to the signed-in account from the settings page.
    link: bool,
}

/// `?next=/path` opens that page after signing in; `?link=1` adds the provider to the current account.
#[get("/auth/[provider]")]
async fn start(ctx: Ctx) -> Result<Response> {
    let auth = ctx.state::<Auth>();
    let provider = auth.providers.find(ctx.param("provider").unwrap_or_default()).ok_or_else(not_found)?;
    let authorization = auth.providers.authorize(provider)?;
    let next = ctx.query_param("next");
    let pending = Pending {
        provider: provider.id().into(),
        state: authorization.state,
        verifier: authorization.verifier,
        next: crate::auth::presentation::local_path(next.as_deref(), "/dashboard"),
        link: ctx.query_param("link").is_some(),
    };
    let value = serde_json::to_string(&pending).or_internal("cannot encode the OAuth state")?;
    // Lax, not Strict: the provider sends the browser back with a cross-site top-level GET.
    let cookie =
        Cookie::new(PENDING_COOKIE, value).max_age(600).secure(!cfg!(debug_assertions)).same_site(SameSite::Lax);
    ctx.set_private_cookie(cookie)?;
    Ok(Response::redirect(StatusCode::FOUND, &authorization.url))
}

#[get("/auth/[provider]/callback")]
async fn callback(ctx: Ctx) -> Result<Response> {
    let pending = ctx.private_cookie(PENDING_COOKIE).and_then(|value| serde_json::from_str::<Pending>(&value).ok());
    ctx.remove_cookie(PENDING_COOKIE);
    let failure_page = if pending.as_ref().is_some_and(|p| p.link) { "/settings" } else { "/sign-in" };
    let location = match finish(&ctx, pending).await {
        Ok(location) => location,
        Err(error) => {
            let message: String = url::form_urlencoded::byte_serialize(error.message().as_bytes()).collect();
            format!("{failure_page}?error={message}")
        }
    };
    Ok(Response::redirect(StatusCode::FOUND, &location))
}

async fn finish(ctx: &Ctx, pending: Option<Pending>) -> Result<String> {
    let expired = || Error::bad_request("The sign-in took too long or was started elsewhere. Try again.");
    let pending = pending.ok_or_else(expired)?;
    let provider_id = ctx.param("provider").unwrap_or_default();
    if pending.provider != provider_id || ctx.query_param("state").as_deref() != Some(pending.state.as_str()) {
        return Err(expired());
    }
    if ctx.query_param("error").is_some() {
        return Err(Error::bad_request("The sign-in was cancelled."));
    }
    let code = ctx.query_param("code").ok_or_else(expired)?;
    let auth = ctx.state::<Auth>();
    let provider = auth.providers.find(provider_id).ok_or_else(not_found)?;
    let profile = auth.providers.complete(provider, code, pending.verifier).await?;
    if pending.link {
        let (_, current) = resolve(ctx).await?.ok_or_else(|| Error::unauthorized("sign in to link an account"))?;
        auth.linker.sign_in(profile, Some(current)).await?;
        ctx.revalidate_path("/settings");
        return Ok("/settings".into());
    }
    let user = auth.linker.sign_in(profile, None).await?;
    let secret = auth.sessions.start(&user, ctx.header("user-agent").unwrap_or("unknown")).await?;
    SessionCookie::set(ctx, secret)?;
    Ok(pending.next)
}
