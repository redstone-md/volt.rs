use super::*;

#[test]
fn recognizes_metadata_files() {
    assert_eq!(Kind::of("favicon", "ico", true), Some(Kind::Favicon));
    assert_eq!(Kind::of("favicon", "ico", false), None);
    assert_eq!(Kind::of("icon2", "png", false), Some(Kind::Icon));
    assert_eq!(Kind::of("icons", "png", false), None);
    assert_eq!(Kind::of("opengraph-image", "webp", false), Some(Kind::OpenGraph));
    assert_eq!(Kind::of("apple-icon", "svg", true), None);
    assert_eq!(Kind::of("robots", "txt", false), None);
}

#[test]
fn describes_head_tags() {
    let dir = std::env::temp_dir().join(format!("volt-metadata-files-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("icon.svg"), "<svg xmlns=\"http://www.w3.org/2000/svg\"/>").unwrap();
    std::fs::write(dir.join("opengraph-image.alt.txt"), " A cover \n").unwrap();
    std::fs::write(dir.join("opengraph-image.gif"), b"GIF89a\x02\x00\x03\x00\x00\x00\x00;").unwrap();
    std::fs::write(dir.join("page.tsx"), "").unwrap();
    let files = File::scan(&dir, "/(site)/blog/[slug]", false).unwrap();
    assert_eq!(files.len(), 2);
    let head = head(&files, "/docs", Some(MetadataRoute::Manifest)).unwrap();
    let og = &head["openGraph"][0];
    assert_eq!(og["url"], format!("/docs/blog/[slug]/opengraph-image.gif?{}", files[1].hash));
    assert_eq!((og["width"].as_u64(), og["height"].as_u64()), (Some(2), Some(3)));
    assert_eq!(og["alt"], "A cover");
    assert_eq!(head["icon"][0]["sizes"], "any");
    assert_eq!(head["icon"][0]["type"], "image/svg+xml");
    assert_eq!(head["manifest"], "/docs/manifest.webmanifest");
    let out = dir.join("out");
    let entries = write(&files, &out).unwrap();
    assert_eq!(entries[0].route, "/blog/[slug]/icon.svg");
    assert!(out.join(&entries[0].file).is_file());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn rejects_two_files_at_one_url() {
    let dir = std::env::temp_dir().join(format!("volt-metadata-groups-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("(shop)")).unwrap();
    std::fs::write(dir.join("icon.png"), b"a").unwrap();
    std::fs::write(dir.join("(shop)/icon.png"), b"b").unwrap();
    let root = File::scan(&dir, "", true).unwrap();
    let shop = File::scan(&dir.join("(shop)"), "/(shop)", false).unwrap();
    assert_eq!(write(root.iter().chain(&root), &dir.join("out")).unwrap().len(), 1);
    let error = write(root.iter().chain(&shop), &dir.join("out")).unwrap_err().to_string();
    assert!(error.contains("two metadata files resolve to `/icon.png`"), "{error}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn recognizes_image_scripts() {
    assert_eq!(Kind::code("opengraph-image", "tsx"), Some(Kind::OpenGraph));
    assert_eq!(Kind::code("icon2", "js"), Some(Kind::Icon));
    assert_eq!(Kind::code("apple-icon", "ts"), Some(Kind::Apple));
    assert_eq!(Kind::code("opengraph-image", "png"), None);
    assert_eq!(Kind::code("sitemap", "ts"), None);
}

#[test]
fn reads_literal_image_exports() {
    let code = r#"
        export const alt = "A cover";
        export const size = { width: 1200, height: 630 } as const;
        export const contentType = `image/jpeg`;
        export default function Image() {}
    "#;
    let config = code::ImageConfig::parse(Path::new("opengraph-image.tsx"), code);
    assert_eq!(config.size, Some((1200, 630)));
    assert_eq!(config.content_type.as_deref(), Some("image/jpeg"));
    assert_eq!(config.alt.as_deref(), Some("A cover"));
    let computed = code::ImageConfig::parse(Path::new("icon.ts"), "export const size = { width: w, height: 32 };");
    assert_eq!(computed.size, None);
}
