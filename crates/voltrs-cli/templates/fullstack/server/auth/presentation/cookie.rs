use voltrs::prelude::*;

use crate::auth::application::SESSION_TTL;

/// The encrypted, httpOnly cookie that carries the session secret.
pub struct SessionCookie;

impl SessionCookie {
    pub const NAME: &'static str = "session";

    pub fn read(ctx: &Ctx) -> Option<String> {
        ctx.private_cookie(Self::NAME)
    }

    pub fn set(ctx: &Ctx, secret: String) -> Result<()> {
        let cookie = Cookie::new(Self::NAME, secret)
            .max_age(SESSION_TTL)
            .secure(!cfg!(debug_assertions))
            .same_site(SameSite::Lax);
        ctx.set_private_cookie(cookie)
    }

    pub fn clear(ctx: &Ctx) {
        ctx.set_cookie(Cookie::removal(Self::NAME));
    }
}

/// Only same-site paths, so `?next=` cannot send users to another origin.
pub fn local_path(path: Option<&str>, fallback: &str) -> String {
    match path {
        Some(path) if path.starts_with('/') && !path.starts_with("//") && !path.starts_with("/\\") => path.to_owned(),
        _ => fallback.to_owned(),
    }
}
