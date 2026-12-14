use super::*;

fn none(_: ConditionKind, _: &str) -> Option<String> {
    None
}

fn matches(source: &str, path: &str) -> bool {
    PathMatcher::new(&[MatcherRule::path(source)]).unwrap().check(path, &none) == Verdict::Yes
}

#[test]
fn translates_parameters() {
    assert!(matches("/about", "/about"));
    assert!(!matches("/about", "/about/team"));
    assert!(matches("/about/:path*", "/about"));
    assert!(matches("/about/:path*", "/about/a/b"));
    assert!(!matches("/about/:path*", "/aboutx"));
    assert!(matches("/blog/:slug", "/blog/x"));
    assert!(!matches("/blog/:slug", "/blog"));
    assert!(matches("/docs/:path+", "/docs/a/b"));
    assert!(!matches("/docs/:path+", "/docs"));
    assert!(matches("/shop/:id?", "/shop"));
    assert!(matches("/post/:id(\\d+)", "/post/12"));
    assert!(!matches("/post/:id(\\d+)", "/post/ab"));
    assert!(matches("/(api|docs)/:rest*", "/api/v1"));
    assert!(matches("/file.json", "/file.json"));
    assert!(!matches("/file.json", "/fileXjson"));
}

#[test]
fn defers_lookarounds_to_javascript() {
    let matcher = PathMatcher::new(&[MatcherRule::path("/((?!api|_volt).*)")]).unwrap();
    let Verdict::Ask(patterns) = matcher.check("/x", &none) else { panic!("expected a script pattern") };
    assert_eq!(patterns, ["^/((?!api|_volt).*)/?$"]);
    assert_eq!(PathMatcher::new(&[]).unwrap().check("/anything", &none), Verdict::Yes);
    assert!(compile("about").is_err());
    assert!(compile("/a/:(x").is_err());
}

#[test]
fn applies_has_and_missing() {
    let condition = |kind, key: Option<&str>, value: Option<&str>| Condition {
        kind,
        key: key.map(str::to_owned),
        value: value.map(str::to_owned),
    };
    let rule = MatcherRule {
        source: "/admin/:path*".into(),
        has: vec![condition(ConditionKind::Header, Some("X-Beta"), Some("on|yes"))],
        missing: vec![condition(ConditionKind::Cookie, Some("session"), None)],
    };
    let matcher = PathMatcher::new(std::slice::from_ref(&rule)).unwrap();
    let request = |header: Option<&'static str>, cookie: Option<&'static str>| {
        move |kind: ConditionKind, key: &str| match kind {
            ConditionKind::Header if key == "x-beta" => header.map(str::to_owned),
            ConditionKind::Cookie if key == "session" => cookie.map(str::to_owned),
            _ => None,
        }
    };
    assert_eq!(matcher.check("/admin/x", &request(Some("yes"), None)), Verdict::Yes);
    assert_eq!(matcher.check("/admin/x", &request(Some("yesno"), None)), Verdict::No);
    assert_eq!(matcher.check("/admin/x", &request(Some("on"), Some("1"))), Verdict::No);
    assert_eq!(matcher.check("/admin/x", &request(None, None)), Verdict::No);
    let host = MatcherRule {
        has: vec![condition(ConditionKind::Host, None, Some(r"(www\.)?example\.com"))],
        ..MatcherRule::path("/")
    };
    let matcher = PathMatcher::new(&[host]).unwrap();
    let on = |name: &'static str| move |kind, _: &str| (kind == ConditionKind::Host).then(|| name.to_owned());
    assert_eq!(matcher.check("/", &on("www.example.com")), Verdict::Yes);
    assert_eq!(matcher.check("/", &on("example.org")), Verdict::No);
    let json = serde_json::to_value([MatcherRule::path("/a"), rule.clone()]).unwrap();
    assert_eq!(json[0], "/a");
    assert_eq!(json[1]["has"][0]["type"], "header");
    assert_eq!(serde_json::from_value::<Vec<MatcherRule>>(json).unwrap()[1], rule);
    assert!(
        PathMatcher::new(&[MatcherRule {
            has: vec![condition(ConditionKind::Query, None, None)],
            ..MatcherRule::path("/")
        }])
        .is_err()
    );
}
