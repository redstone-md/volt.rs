use super::*;

fn config(base: &str, trailing_slash: bool) -> Config {
    let mut config = Config::default();
    config.build.base_path = base.into();
    config.build.trailing_slash = trailing_slash;
    config
}

#[test]
fn maps_app_paths() {
    let plain = config("", false);
    assert_eq!(plain.app_path("/"), Some("/"));
    assert_eq!(plain.app_path("/about/"), Some("/about"));
    let docs = config("/docs", false);
    assert_eq!(docs.app_path("/docs"), Some("/"));
    assert_eq!(docs.app_path("/docs/"), Some("/"));
    assert_eq!(docs.app_path("/docs/a/b"), Some("/a/b"));
    assert_eq!(docs.app_path("/docsx"), None);
    assert_eq!(docs.app_path("/"), None);
}

#[test]
fn canonical_paths_stay_on_the_same_host() {
    let plain = config("", false);
    assert_eq!(plain.canonical_path("/about"), None);
    assert_eq!(plain.canonical_path("/about/").as_deref(), Some("/about"));
    assert_eq!(plain.canonical_path("//evil.com/").as_deref(), Some("/evil.com"));
    assert_eq!(plain.canonical_path("//evil.com").as_deref(), Some("/evil.com"));
    assert_eq!(plain.canonical_path("/\\evil.com/").as_deref(), Some("/evil.com"));
    assert_eq!(plain.canonical_path("/\\/evil.com").as_deref(), Some("/evil.com"));
    let docs = config("/docs", true);
    assert_eq!(docs.canonical_path("/docs/a/"), None);
    assert_eq!(docs.canonical_path("/docs//evil.com/").as_deref(), Some("/evil.com"));
    assert_eq!(docs.public_path("/evil.com"), "/docs/evil.com");
    assert_eq!(docs.canonical_path("/other/"), None);
}

#[test]
fn builds_public_paths() {
    let plain = config("", false);
    assert_eq!(plain.public_path("/"), "/");
    assert_eq!(plain.public_path("/\\evil.com"), "/evil.com");
    assert_eq!(plain.public_path("/about/?x=1"), "/about?x=1");
    assert_eq!(plain.public_path("https://x.dev/a/"), "https://x.dev/a/");
    let docs = config("/docs", true);
    assert_eq!(docs.public_path("/"), "/docs/");
    assert_eq!(docs.public_path("/a#top"), "/docs/a/#top");
    assert_eq!(docs.public_path("/feed.xml"), "/docs/feed.xml");
    assert_eq!(config("/docs", false).public_path("/"), "/docs");
    assert_eq!(normalize_base_path("/docs/").as_deref(), Some("/docs"));
    assert!(normalize_base_path("docs").is_none());
}

fn i18n() -> I18nConfig {
    let mut i18n = I18nConfig { locales: vec!["en".into(), "de".into(), "pt-BR".into()], ..I18nConfig::default() };
    i18n.validate().unwrap();
    i18n
}

#[test]
fn splits_and_localizes_paths() {
    let i18n = i18n();
    assert_eq!(i18n.default_locale, "en");
    assert_eq!(i18n.split("/de/about"), (Some("de"), "/about"));
    assert_eq!(i18n.split("/de"), (Some("de"), "/"));
    assert_eq!(i18n.split("/pt-br/x"), (Some("pt-BR"), "/x"));
    assert_eq!(i18n.split("/design"), (None, "/design"));
    assert_eq!(i18n.split("/"), (None, "/"));
    assert_eq!(i18n.localize("de", "/"), "/de");
    assert_eq!(i18n.localize("en", "/a"), "/a");
    assert_eq!(i18n.localize_href("de", "/login?next=1"), "/de/login?next=1");
    assert_eq!(i18n.localize_href("de", "/en/a"), "/en/a");
    assert_eq!(i18n.localize_href("de", "https://x.dev/"), "https://x.dev/");
    let variants: Vec<String> = i18n.variants("/a").into_iter().map(|(_, p)| p).collect();
    assert_eq!(variants, ["/a", "/de/a", "/pt-BR/a"]);
    assert_eq!(I18nConfig::default().localize("de", "/a"), "/a");
}

#[test]
fn localized_paths_stay_on_the_same_host() {
    let i18n = i18n();
    let (locale, tail) = i18n.split("/en//evil.com");
    assert_eq!((locale, tail), (Some("en"), "//evil.com"));
    assert_eq!(i18n.localize("en", tail), "/evil.com");
    assert_eq!(i18n.localize("en", "/\\evil.com"), "/evil.com");
    assert_eq!(i18n.localize("en", "/\\/evil.com/x"), "/evil.com/x");
    assert_eq!(i18n.localize("de", "//evil.com"), "/de/evil.com");
}

#[test]
fn rejects_duplicate_locales() {
    for locales in [["en", "EN"], ["de", "de"]] {
        let mut i18n = I18nConfig { locales: locales.map(String::from).to_vec(), ..I18nConfig::default() };
        assert!(i18n.validate().is_err(), "{locales:?}");
    }
}

#[test]
fn negotiates_accept_language() {
    let i18n = i18n();
    assert_eq!(i18n.negotiate("fr;q=0.9, de-AT;q=0.8, en;q=0.5"), Some("de"));
    assert_eq!(i18n.negotiate("de;q=0.2, en"), Some("en"));
    assert_eq!(i18n.negotiate("pt"), Some("pt-BR"));
    assert_eq!(i18n.negotiate("fr, *"), None);
    assert_eq!(i18n.negotiate("de;q=0"), None);
    let regions = I18nConfig { locales: vec!["en-GB".into(), "en".into()], ..I18nConfig::default() };
    assert_eq!(regions.negotiate("en-US, en;q=0.9"), Some("en"));
    assert_eq!(regions.negotiate("en-GB, en;q=0.9"), Some("en-GB"));
    let mut bad = I18nConfig { locales: vec!["en".into()], default_locale: "de".into(), ..I18nConfig::default() };
    assert!(bad.validate().is_err());
}

fn pattern(hostname: &str, pathname: Option<&str>) -> RemotePattern {
    let mut pattern = RemotePattern {
        protocol: Some("https:".into()),
        hostname: hostname.into(),
        port: None,
        pathname: pathname.map(String::from),
        search: None,
    };
    pattern.validate().unwrap();
    pattern
}

fn url(raw: &str) -> RemoteUrl {
    RemoteUrl::parse(raw).unwrap_or_else(|| panic!("{raw} should parse"))
}

#[test]
fn matches_remote_patterns() {
    let exact = pattern("cdn.example.com", Some("/img/**"));
    assert!(exact.matches(&url("https://cdn.example.com/img/a/b.png")));
    assert!(exact.matches(&url("https://CDN.example.com/img/a.png?v=1")));
    assert!(!exact.matches(&url("http://cdn.example.com/img/a.png")));
    assert!(!exact.matches(&url("https://cdn.example.com/other/a.png")));
    assert!(!exact.matches(&url("https://cdn.example.com.evil.dev/img/a.png")));
    let one = pattern("*.example.com", Some("/*.png"));
    assert!(one.matches(&url("https://a.example.com/x.png")));
    assert!(!one.matches(&url("https://a.b.example.com/x.png")));
    assert!(!one.matches(&url("https://a.example.com/dir/x.png")));
    assert!(!one.matches(&url("https://example.com/x.png")));
    let nested = pattern("cdn.example.com", Some("/a/**/b/*.png"));
    assert!(nested.matches(&url("https://cdn.example.com/a/x/y/b/c.png")));
    assert!(nested.matches(&url("https://cdn.example.com/a//b/c.png")));
    assert!(!nested.matches(&url("https://cdn.example.com/a/x/b/c/d.png")));
    assert!(!nested.matches(&url("https://cdn.example.com/a/x/b/c.jpg")));
    let any = pattern("**.example.com", None);
    assert!(any.matches(&url("https://a.b.example.com/deep/x.png")));
    let mut port = pattern("localhost", None);
    port.port = Some(8080);
    assert!(port.matches(&url("https://localhost:8080/a")));
    assert!(!port.matches(&url("https://localhost:9090/a")));
    assert_eq!(url("https://Localhost:8080/a?b#c").href(), "https://localhost:8080/a?b");
}

#[test]
fn rejects_ambiguous_remote_urls() {
    for bad in [
        "https://user@cdn.example.com/a.png",
        "https://cdn.example.com@evil.dev/a.png",
        "ftp://cdn.example.com/a.png",
        "https:///a.png",
        "https://cdn.example.com:99999/a.png",
        "https://cdn.example.com/a/../b.png",
        "https://cdn.example.com/a/%2e%2e/b.png",
        "https://cdn.example.com/a/%2E./b.png",
        "https://cdn.example.com/a/.%2e/b.png",
        "https://cdn.example.com/a/%2e/b.png",
        "https://cdn.example.com/a/..%2fb.png",
        "https://cdn.example.com/a/%5C..%5Cb.png",
        "https://cdn.example.com\\@evil.dev/",
        "//cdn.example.com/a.png",
    ] {
        assert!(RemoteUrl::parse(bad).is_none(), "{bad}");
    }
    assert_eq!(url("https://cdn.example.com").pathname, "/");
    assert_eq!(url("https://cdn.example.com/a%2e.png").pathname, "/a%2e.png");
    let allowed = pattern("cdn.example.com", Some("/allowed/**"));
    assert!(RemoteUrl::parse("https://cdn.example.com/allowed/%2e%2e/secret/x.png").is_none());
    assert!(allowed.matches(&url("https://cdn.example.com/allowed/%2e%2ex/y.png")));
}

#[test]
fn validates_image_config() {
    let mut images = ImageConfig { formats: vec!["image/jxl".into()], ..ImageConfig::default() };
    assert!(images.validate().is_err());
    let mut images = ImageConfig { device_sizes: vec![1200, 640, 640], ..ImageConfig::default() };
    images.validate().unwrap();
    assert_eq!(images.device_sizes, [640, 1200]);
    assert_eq!(images.widths().first(), Some(&16));
    let mut images = ImageConfig { qualities: vec![90, 40, 75], ..ImageConfig::default() };
    images.validate().unwrap();
    assert_eq!(images.qualities, [40, 75, 90]);
    assert_eq!(images.closest_quality(50), 40);
    assert_eq!(images.closest_quality(100), 90);
    assert_eq!(ImageConfig::default().closest_quality(30), 75);
    assert!(ImageConfig { qualities: vec![0], ..ImageConfig::default() }.validate().is_err());
    assert!(ImageConfig { qualities: Vec::new(), ..ImageConfig::default() }.validate().is_err());
    let mut images = ImageConfig::default();
    images.remote_patterns.push(RemotePattern {
        protocol: Some("ftp".into()),
        hostname: "x".into(),
        port: None,
        pathname: None,
        search: None,
    });
    assert!(images.validate().is_err());
}

#[test]
fn export_dir_stays_inside_the_project() {
    for ok in ["out", "./dist/site", "build/out"] {
        assert!(is_subdirectory(ok), "{ok}");
    }
    for bad in ["", ".", "..", "../..", "out/../..", "/home/user/other", "./"] {
        assert!(!is_subdirectory(bad), "{bad}");
    }
}
