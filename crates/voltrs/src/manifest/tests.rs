use super::*;

#[test]
fn names_prerendered_files() {
    assert_eq!(prerender_file("/", "html").as_deref(), Some("prerender/index.html"));
    assert_eq!(prerender_file("/blog/a%20b/", "json").as_deref(), Some("prerender/blog/a b.json"));
    assert!(file_stem("/a/%2e%2e/b").is_none());
    assert!(same_path("/blog/a%20b/", "/blog/a b"));
}

#[test]
fn enforces_dynamic_params() {
    let entry = RouteEntry { paths: vec!["/blog/a".into()], dynamic_params: false, ..RouteEntry::default() };
    assert!(entry.accepts("/blog/a/"));
    assert!(!entry.accepts("/blog/b"));
    let json = serde_json::to_string(&RouteEntry::default()).unwrap();
    assert!(!json.contains("dynamicParams"));
    let back: RouteEntry = serde_json::from_str(&json).unwrap();
    assert!(back.dynamic_params);
}
