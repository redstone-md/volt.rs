use super::*;

#[test]
fn renders_sitemap() {
    let mut config = Config::default();
    config.site.url = "https://volt.rs/".into();
    let xml = sitemap(&config, &[SitemapEntry::new("/blog?a=1&b=2").priority(0.8)]);
    assert!(xml.contains("<loc>https://volt.rs/blog?a=1&amp;b=2</loc>"));
    assert!(xml.contains("<priority>0.8</priority>"));
    assert!(robots(&config).contains("Sitemap: https://volt.rs/sitemap.xml"));
    assert!(!xml.contains("xhtml"));
}

#[test]
fn lists_locale_variants_with_alternates() {
    let mut config = Config::default();
    config.site.url = "https://volt.rs".into();
    config.i18n.locales = vec!["en".into(), "de".into()];
    config.i18n.default_locale = "en".into();
    let entries = [SitemapEntry::new("/"), SitemapEntry::new("/about"), SitemapEntry::new("/de/only")];
    let xml = sitemap(&config, &entries);
    for loc in ["https://volt.rs/", "https://volt.rs/de", "https://volt.rs/about", "https://volt.rs/de/about"] {
        assert!(xml.contains(&format!("<loc>{loc}</loc>")), "{loc}");
    }
    assert!(xml.contains("<xhtml:link rel=\"alternate\" hreflang=\"de\" href=\"https://volt.rs/de/about\"/>"));
    assert!(xml.contains("hreflang=\"x-default\" href=\"https://volt.rs/about\""));
    assert_eq!(xml.matches("<loc>https://volt.rs/de/only</loc>").count(), 1);
    assert_eq!(xml.matches("<url>").count(), 5);
}

#[test]
fn renders_code_robots() {
    let robots: Robots = serde_json::from_str(
        r#"{"rules":[{"userAgent":"*","allow":"/","disallow":["/admin","/tmp"]},{"userAgent":["a","b"],"crawlDelay":2}],"sitemap":"https://x.dev/sitemap.xml","host":"https://x.dev"}"#,
    )
    .unwrap();
    assert_eq!(
        robots.render(),
        "User-Agent: *\nAllow: /\nDisallow: /admin\nDisallow: /tmp\n\nUser-Agent: a\nUser-Agent: b\nCrawl-delay: 2\n\nHost: https://x.dev\nSitemap: https://x.dev/sitemap.xml\n"
    );
    assert_eq!(MetadataRoute::from_path("/manifest.webmanifest"), Some(MetadataRoute::Manifest));
}

#[test]
fn indexes_generated_sitemaps() {
    let config = Config::default();
    let xml = sitemap_index(&config, &["0".into(), "a b".into()], false);
    assert!(xml.contains("<sitemapindex"));
    assert!(!xml.contains(PROVIDERS_SITEMAP));
    assert!(sitemap_index(&config, &["0".into()], true).contains("/sitemap-providers.xml</loc>"));
    assert!(xml.contains("/sitemap/0.xml</loc>"));
    assert!(xml.contains("/sitemap/a%20b.xml</loc>"));
    assert_eq!(sitemap_id("/sitemap/3.xml").as_deref(), Some("3"));
    assert_eq!(sitemap_id("/sitemap/a%20b.xml").as_deref(), Some("a b"));
    assert_eq!(sitemap_id("/sitemap/a%2Fb.xml"), None);
    assert_eq!(sitemap_id("/sitemap.xml"), None);
    assert_eq!(sitemap_id("/sitemap/a/b.xml"), None);
}
