use voltrs::prelude::*;

use super::guards::{current, signed_in};
use super::sessions::{SESSION_COOKIE, SESSION_TTL, SessionStore};
use super::users::{User, UserStore};

#[model]
pub struct SignUp {
    pub name: String,
    pub email: String,
    pub password: String,
    /// Local path to open after signing in.
    pub next: Option<String>,
}

#[model]
pub struct SignIn {
    pub email: String,
    pub password: String,
    pub next: Option<String>,
}

#[model]
pub struct RevokeSession {
    pub id: String,
}

#[action]
async fn sign_up(ctx: Ctx, input: SignUp) -> Result<()> {
    let name = input.name.trim().to_owned();
    let email = input.email.trim().to_lowercase();
    let mut errors = Vec::new();
    if name.is_empty() || name.chars().count() > 60 {
        errors.push(("name", "Enter a name of up to 60 characters"));
    }
    if !valid_email(&email) {
        errors.push(("email", "Enter a valid email address"));
    }
    if !(8..=128).contains(&input.password.chars().count()) {
        errors.push(("password", "Use 8 to 128 characters"));
    }
    if !errors.is_empty() {
        return Err(Error::validation(errors));
    }
    let user = ctx.state::<UserStore>().register(name, email, input.password).await?;
    start_session(&ctx, &user, input.next.as_deref())
}

#[action]
async fn sign_in(ctx: Ctx, input: SignIn) -> Result<()> {
    let email = input.email.trim().to_lowercase();
    let user = ctx.state::<UserStore>().authenticate(&email, input.password).await?;
    let user = user.ok_or_else(|| Error::validation([("password", "Wrong email or password")]))?;
    start_session(&ctx, &user, input.next.as_deref())
}

#[action(guard = signed_in)]
async fn sign_out(ctx: Ctx) -> Result<()> {
    let (user, session) = current(&ctx)?;
    ctx.state::<SessionStore>().revoke(user.id, &session.id)?;
    ctx.set_cookie(Cookie::removal(SESSION_COOKIE));
    Err(redirect("/"))
}

#[action(guard = signed_in)]
async fn revoke_session(ctx: Ctx, input: RevokeSession) -> Result<()> {
    let (user, _) = current(&ctx)?;
    ctx.state::<SessionStore>().revoke(user.id, &input.id)?;
    ctx.revalidate_path("/dashboard");
    Ok(())
}

/// Sets the session cookie and redirects, the way Next.js `redirect()` ends an action.
fn start_session(ctx: &Ctx, user: &User, next: Option<&str>) -> Result<()> {
    let session = ctx.state::<SessionStore>().create(user.id, ctx.header("user-agent").unwrap_or("unknown"))?;
    let cookie = Cookie::new(SESSION_COOKIE, session.id)
        .max_age(SESSION_TTL as i64)
        .secure(!cfg!(debug_assertions))
        .same_site(SameSite::Lax);
    ctx.set_private_cookie(cookie)?;
    Err(redirect(next.filter(|path| is_local(path)).unwrap_or("/dashboard")))
}

/// Only same-site paths, so `?next=` cannot send users to another origin.
fn is_local(path: &str) -> bool {
    path.starts_with('/') && !path.starts_with("//") && !path.starts_with("/\\")
}

fn valid_email(email: &str) -> bool {
    email.len() <= 254 && email.split_once('@').is_some_and(|(local, domain)| !local.is_empty() && domain.contains('.'))
}
