use base64::Engine;
use voltrs::prelude::*;

use crate::modules::store::exchange::ApiKeyService;
use crate::modules::store::exchange::domain::ApiKey;

/// Cookie 1C sends back after `checkauth`, instead of credentials, for the rest of the exchange.
pub const SESSION_COOKIE: &str = "exchange_session";

/// Lets the request through with a valid key: `Authorization: Bearer <key>`, HTTP basic auth with the key as the
/// password (what 1C sends), or a session cookie from `checkauth`.
pub async fn api_key(ctx: &Ctx) -> Result<()> {
    let keys = ctx.state::<ApiKeyService>();
    let key = match credentials(ctx) {
        Some(secret) => keys.verify(&secret).await?,
        None => session(ctx).await?.ok_or_else(|| Error::unauthorized("an exchange api key is required"))?,
    };
    ctx.insert_extension(key);
    Ok(())
}

fn credentials(ctx: &Ctx) -> Option<String> {
    let header = ctx.header("authorization")?;
    if let Some(token) = header.strip_prefix("Bearer ") {
        return Some(token.trim().to_owned());
    }
    let encoded = header.strip_prefix("Basic ")?;
    let decoded = base64::engine::general_purpose::STANDARD.decode(encoded.trim()).ok()?;
    let text = String::from_utf8(decoded).ok()?;
    text.split_once(':').map(|(_, password)| password.to_owned())
}

async fn session(ctx: &Ctx) -> Result<Option<ApiKey>> {
    let Some(token) = ctx.cookie(SESSION_COOKIE) else { return Ok(None) };
    ctx.state::<ApiKeyService>().session(&token).await
}
