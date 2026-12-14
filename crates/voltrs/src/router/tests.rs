use super::*;

#[test]
fn canonicalizes_paths() {
    assert_eq!(canonical_path("/dash%62oard"), "/dashboard");
    assert_eq!(canonical_path("//dashboard//x/"), "/dashboard/x");
    assert_eq!(canonical_path("/a/./b/../%2e%2E/dashboard"), "/dashboard");
    assert_eq!(canonical_path("/../.."), "/");
    assert_eq!(canonical_path("/a%2Fb/caf%c3%a9"), "/a%2Fb/caf%C3%A9");
    // Decoding once more must not change what the router sees.
    assert_eq!(canonical_path("/dash%2562oard"), "/dash%2562oard");
    assert_eq!(canonical_path("/a%5Cb c"), "/a%5Cb%20c");
    let pattern = RoutePattern::parse("/blog/[slug]");
    assert_eq!(pattern.matches(&canonical_path("/blog/a%2Fb")).unwrap().get("slug"), Some("a/b"));
    assert!(RoutePattern::parse("/dashboard").matches(&canonical_path("/dash%2562oard")).is_none());
}

#[test]
fn parses_groups_and_params() {
    assert_eq!(RoutePattern::parse("/(marketing)/blog/[slug]").as_str(), "/blog/[slug]");
    assert_eq!(RoutePattern::parse("/").as_str(), "/");
}

#[test]
fn matches_segments() {
    let p = RoutePattern::parse("/blog/[slug]");
    assert_eq!(p.matches("/blog/hello").unwrap().get("slug"), Some("hello"));
    assert!(p.matches("/blog").is_none());
    assert!(p.matches("/blog/a/b").is_none());
    let all = RoutePattern::parse("/docs/[...path]");
    assert_eq!(all.matches("/docs/a/b").unwrap().get_all("path"), vec!["a", "b"]);
    assert!(all.matches("/docs").is_none());
    let opt = RoutePattern::parse("/shop/[[...rest]]");
    assert!(opt.matches("/shop").is_some());
    assert_eq!(opt.matches("/shop/x%20y").unwrap().get("rest"), Some("x y"));
}

#[test]
fn matches_segments_after_catch_alls() {
    let icon = RoutePattern::parse("/docs/[...slug]/icon.png");
    assert_eq!(icon.matches("/docs/a/b/icon.png").unwrap().get_all("slug"), vec!["a", "b"]);
    assert!(icon.matches("/docs/icon.png").is_none());
    assert!(icon.matches("/docs/a/b").is_none());
    let optional = RoutePattern::parse("/shop/[[...rest]]/opengraph-image.png");
    assert!(optional.matches("/shop/opengraph-image.png").unwrap().get("rest").is_none());
    assert_eq!(optional.matches("/shop/x/opengraph-image.png").unwrap().get("rest"), Some("x"));
    assert!(optional.matches("/opengraph-image.png").is_none());
}

#[test]
fn prefers_specific_routes() {
    let router: Router<u8> = [("/[...all]".to_owned(), 0), ("/blog/[slug]".to_owned(), 1), ("/blog/new".to_owned(), 2)]
        .into_iter()
        .collect();
    assert_eq!(*router.find("/blog/new").unwrap().1, 2);
    assert_eq!(*router.find("/blog/x").unwrap().1, 1);
    assert_eq!(*router.find("/a/b").unwrap().1, 0);
    assert_eq!(*router.find_by("/blog/new", |v| *v != 2).unwrap().1, 1);
    assert!(RoutePattern::parse("/shop/[id]").same_paths(&RoutePattern::parse("/shop/[slug]")));
    assert!(!RoutePattern::parse("/shop/[id]").same_paths(&RoutePattern::parse("/shop/[...id]")));
    assert!(!RoutePattern::parse("/shop/new").same_paths(&RoutePattern::parse("/shop/[id]")));
}

#[test]
fn builds_hrefs_from_static_params() {
    let params = Params::from_json(&serde_json::json!({ "slug": "a b", "rest": ["x", 1] })).unwrap();
    assert_eq!(RoutePattern::parse("/blog/[slug]").href(&params).as_deref(), Some("/blog/a%20b"));
    assert_eq!(RoutePattern::parse("/[...rest]").href(&params).as_deref(), Some("/x/1"));
    assert!(RoutePattern::parse("/[id]").href(&params).is_none());
    assert_eq!(RoutePattern::parse("/shop/[[...all]]").href(&params).as_deref(), Some("/shop"));
}

#[test]
fn fills_patterns() {
    let p = RoutePattern::parse("/blog/[slug]");
    let params = p.matches("/blog/x").unwrap();
    assert_eq!(RoutePattern::parse("/posts/[slug]").fill(&params), "/posts/x");
}
