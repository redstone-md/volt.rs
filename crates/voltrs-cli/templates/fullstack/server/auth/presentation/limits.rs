use std::time::Duration;

use voltrs::prelude::*;

use crate::app::Services;

/// Fixed-window request limits per client address, counted in the shared cache.
pub struct RateLimit {
    bucket: &'static str,
    max: u64,
    window: Duration,
}

impl RateLimit {
    pub const SIGN_IN: RateLimit = RateLimit::new("sign-in", 10, 60);
    pub const SIGN_UP: RateLimit = RateLimit::new("sign-up", 5, 600);
    pub const EMAIL: RateLimit = RateLimit::new("email", 5, 600);

    pub const fn new(bucket: &'static str, max: u64, window_secs: u64) -> Self {
        Self { bucket, max, window: Duration::from_secs(window_secs) }
    }

    pub async fn check(&self, ctx: &Ctx) -> Result<()> {
        let key = format!("rate:{}:{}", self.bucket, client_address(ctx));
        if ctx.state::<Services>().cache.hit(&key, self.window).await? > self.max {
            return Err(Error::new(StatusCode::TOO_MANY_REQUESTS, "too many attempts, try again in a few minutes"));
        }
        Ok(())
    }
}

/// The peer address, or the first `X-Forwarded-For` hop when TRUST_PROXY=1 (behind a load balancer).
fn client_address(ctx: &Ctx) -> String {
    let forwarded = std::env::var("TRUST_PROXY").is_ok_and(|v| v == "1");
    let header = forwarded.then(|| ctx.header("x-forwarded-for")).flatten();
    match header.and_then(|value| value.split(',').next()) {
        Some(address) => address.trim().to_owned(),
        None => ctx.remote_addr().map(|a| a.ip().to_string()).unwrap_or_default(),
    }
}
