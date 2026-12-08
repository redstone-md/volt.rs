use bytes::Bytes;
use voltrs::State;
use voltrs::prelude::*;

fn request(cookie: Option<&str>) -> Ctx {
    let mut request = http::Request::builder().uri("/");
    if let Some(cookie) = cookie {
        request = request.header("cookie", cookie);
    }
    Ctx::from_request(request.body(Bytes::new()).unwrap(), State::default())
}

/// `name=value` of the first `Set-Cookie` header.
fn sent(ctx: &Ctx) -> String {
    let (_, header) = ctx.response_headers().into_iter().find(|(name, _)| name == "set-cookie").unwrap();
    header.split(';').next().unwrap().to_owned()
}

#[test]
fn signed_and_private_cookies_round_trip_through_headers() {
    // SAFETY: the only test in this binary, run before any thread reads the environment.
    unsafe { std::env::set_var("VOLT_SECRET", "an example secret that is long enough") };

    let ctx = request(None);
    ctx.set_signed_cookie(Cookie::new("session", "user:42").max_age(3600)).unwrap();
    let signed = sent(&ctx);
    assert!(signed.starts_with("session=user%3A42%2E"));
    assert_eq!(request(Some(&signed)).signed_cookie("session").as_deref(), Some("user:42"));
    assert_eq!(request(Some(&signed.replace("42", "1"))).signed_cookie("session"), None);
    assert_eq!(request(Some("session=user%3A42")).signed_cookie("session"), None);

    let ctx = request(None);
    ctx.set_private_cookie(Cookie::new("prefs", "theme=dark")).unwrap();
    let private = sent(&ctx);
    assert!(!private.contains("dark"));
    assert_eq!(request(Some(&private)).private_cookie("prefs").as_deref(), Some("theme=dark"));
    assert_eq!(request(Some(&private)).signed_cookie("prefs"), None);
}
