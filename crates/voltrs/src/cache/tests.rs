use super::*;

fn page(body: &str) -> CachedPage {
    CachedPage { response: Response::html(body.to_owned()), data: None, tags: Vec::new() }
}

fn put(cache: &PageCache, path: &str, query: &str, body: &str, ttl: Option<Duration>) {
    cache.put(key(path, query, "en"), &page(body), ttl, cache.ticket());
}

fn cached(cache: &PageCache, key: &str) -> bool {
    matches!(cache.get(key), Lookup::Fresh(_))
}

#[test]
fn serves_stale_once_per_refresh() {
    let cache = PageCache::new(1 << 20);
    put(&cache, "/a", "", "a", Some(Duration::ZERO));
    assert!(matches!(cache.get("/a?#en"), Lookup::Stale { refresh: true, .. }));
    assert!(matches!(cache.get("/a?#en"), Lookup::Stale { refresh: false, .. }));
    put(&cache, "/a", "", "b", Some(Duration::from_secs(60)));
    assert!(cached(&cache, "/a?#en"));
    assert!(matches!(cache.get("/b?#en"), Lookup::Miss));
}

#[test]
fn invalidates_paths_patterns_and_prefixes() {
    let cache = PageCache::new(1 << 20);
    for path in ["/", "/blog", "/blog/a", "/blog/b", "/blogger"] {
        put(&cache, path, "", path, None);
    }
    put(&cache, "/blog/a", "x=1", "q", None);
    assert_eq!(Target::Path("/blog/a/".into()).apply(&cache), 2);
    assert_eq!(Target::Path("/blog/[slug]".into()).apply(&cache), 1);
    assert_eq!(Target::Prefix("/blog".into()).apply(&cache), 1);
    assert!(cached(&cache, "/blogger?#en"));
    assert_eq!(Target::Prefix("/".into()).apply(&cache), 2);
}

#[test]
fn revalidating_a_path_purges_every_locale() {
    let cache = PageCache::new(1 << 20);
    for locale in ["en", "de"] {
        cache.put(key("/about", "", locale), &page(locale), None, cache.ticket());
    }
    assert!(cached(&cache, "/about?#de"));
    assert_eq!(Target::Path("/about".into()).apply(&cache), 2);
}

#[test]
fn revalidating_a_prefixed_path_purges_that_locale() {
    let locales = vec!["en".into(), "de".into()];
    let i18n = I18nConfig { locales, default_locale: "en".into(), ..I18nConfig::default() };
    let cache = PageCache { i18n, ..PageCache::new(1 << 20) };
    for locale in ["en", "de"] {
        for path in ["/about", "/blog/a"] {
            cache.put(key(path, "", locale), &page(locale), None, cache.ticket());
        }
    }
    assert_eq!(Target::Path("/de/about".into()).apply(&cache), 1);
    assert!(cached(&cache, "/about?#en"));
    assert_eq!(Target::Path("/EN/blog/[slug]".into()).apply(&cache), 1);
    assert!(cached(&cache, "/blog/a?#de"));
    assert_eq!(Target::Prefix("/de".into()).apply(&cache), 1);
    assert!(cached(&cache, "/about?#en"));
}

#[test]
fn evicts_least_recently_used_within_budget() {
    let body = "x".repeat(100);
    let cache = PageCache::new(350);
    for path in ["/a", "/b", "/c"] {
        put(&cache, path, "", &body, None);
    }
    assert!(cached(&cache, "/a?#en"));
    put(&cache, "/d", "", &body, None);
    assert!(matches!(cache.get("/b?#en"), Lookup::Miss));
    for kept in ["/a?#en", "/c?#en", "/d?#en"] {
        assert!(cached(&cache, kept), "{kept}");
    }
    put(&cache, "/huge", "", &"x".repeat(400), None);
    assert!(matches!(cache.get("/huge?#en"), Lookup::Miss));
    assert!(cache.entries.read().unwrap().bytes <= 350);
}

#[test]
fn keeps_pinned_paths_and_drops_renders_older_than_a_purge() {
    let cache = PageCache::new(0);
    cache.entries.write().unwrap().pinned.insert(key("/a", "", "en"));
    put(&cache, "/a", "", "a", None);
    put(&cache, "/b", "", "b", None);
    assert!(cached(&cache, "/a?#en"));
    assert!(matches!(cache.get("/b?#en"), Lookup::Miss));

    let ticket = cache.ticket();
    assert_eq!(Target::Path("/a".into()).apply(&cache), 1);
    cache.put(key("/a", "", "en"), &page("old"), None, ticket);
    assert!(matches!(cache.get("/a?#en"), Lookup::Miss));
    put(&cache, "/a", "", "new", None);
    assert!(cached(&cache, "/a?#en"));
}

#[test]
fn revalidating_a_tag_purges_the_pages_rendered_with_it() {
    let cache = PageCache::new(1 << 20);
    for (path, tags) in [("/a", vec!["posts"]), ("/b", vec!["posts", "users"]), ("/c", vec![])] {
        let page = CachedPage { tags: tags.into_iter().map(str::to_owned).collect(), ..page(path) };
        cache.put(key(path, "", "en"), &page, None, cache.ticket());
    }
    assert_eq!(Target::Tag("users".into()).apply(&cache), 1);
    assert_eq!(Target::Tag("posts".into()).apply(&cache), 1);
    assert!(cached(&cache, "/c?#en"));
}
