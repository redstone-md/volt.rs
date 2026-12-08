use bytes::Bytes;
use voltrs::State;
use voltrs::prelude::*;
use voltrs::registry;

#[derive(Clone, Debug)]
struct User(String);

/// Lets a request in when it carries `x-user`, handing the user to the handler.
async fn signed_in(ctx: &Ctx) -> Result<()> {
    let name = ctx.header("x-user").ok_or_else(|| Error::unauthorized("sign in first"))?;
    ctx.insert_extension(User(name.to_owned()));
    Ok(())
}

async fn admin(ctx: &Ctx) -> Result<()> {
    let user: User = ctx.require_extension()?;
    if user.0 == "root" { Ok(()) } else { Err(Error::forbidden("admins only")) }
}

#[model]
struct Note {
    text: String,
}

#[action(guard = signed_in)]
async fn whoami(ctx: Ctx, note: Note) -> Result<String> {
    let user: User = ctx.require_extension()?;
    Ok(format!("{}: {}", user.0, note.text))
}

#[action(guard = signed_in, guard = admin)]
async fn wipe() -> Result<bool> {
    Ok(true)
}

#[loader("/account", guard = signed_in)]
async fn account(ctx: Ctx) -> Result<String> {
    Ok(ctx.require_extension::<User>()?.0)
}

#[get("/api/me", guard = signed_in)]
async fn me(ctx: Ctx) -> Result<String> {
    Ok(ctx.require_extension::<User>()?.0)
}

fn ctx(user: Option<&str>) -> Ctx {
    let mut request = http::Request::builder().method("POST").uri("/");
    if let Some(user) = user {
        request = request.header("x-user", user);
    }
    Ctx::from_request(request.body(Bytes::new()).unwrap(), State::default())
}

fn json(body: &str) -> voltrs::__private::Payload {
    voltrs::__private::Payload::Json(Bytes::from(body.to_owned()))
}

fn action(name: &str) -> &'static registry::ActionDef {
    registry::actions().find(|a| a.name == name).unwrap()
}

#[tokio::test]
async fn action_guard_rejects_before_decoding_input() {
    // An invalid body still answers 401: the guard runs first, so input errors do not leak shape.
    let error = (action("whoami").handler)(ctx(None), json("not json")).await.unwrap_err();
    assert_eq!(error.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn action_guard_hands_values_to_the_handler() {
    let value = (action("whoami").handler)(ctx(Some("ana")), json(r#"{"text":"hi"}"#)).await.unwrap();
    assert_eq!(value, json!("ana: hi"));
}

#[tokio::test]
async fn guards_run_in_order() {
    let denied = (action("wipe").handler)(ctx(Some("ana")), json("")).await.unwrap_err();
    assert_eq!(denied.status(), StatusCode::FORBIDDEN);
    let allowed = (action("wipe").handler)(ctx(Some("root")), json("")).await.unwrap();
    assert_eq!(allowed, json!(true));
}

#[tokio::test]
async fn loader_and_api_guards() {
    let loader = registry::loaders().find(|l| l.route == "/account").unwrap();
    assert_eq!((loader.handler)(ctx(None)).await.unwrap_err().status(), StatusCode::UNAUTHORIZED);
    assert_eq!((loader.handler)(ctx(Some("ana"))).await.unwrap(), json!("ana"));

    let api = registry::apis().find(|a| a.path == "/api/me").unwrap();
    assert_eq!((api.handler)(ctx(None)).await.status, StatusCode::UNAUTHORIZED);
    assert_eq!((api.handler)(ctx(Some("ana"))).await.status, StatusCode::OK);
}

#[test]
fn missing_extension_is_an_internal_error() {
    let error = ctx(None).require_extension::<User>().unwrap_err();
    assert_eq!(error.status(), StatusCode::INTERNAL_SERVER_ERROR);
}
