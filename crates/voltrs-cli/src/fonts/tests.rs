use super::*;

#[test]
fn recognizes_loaders() {
    assert_eq!(Loader::from_specifier("next/font/google"), Some(Loader::Google));
    assert_eq!(Loader::from_specifier("volt-rs/font/local"), Some(Loader::Local));
    assert_eq!(Loader::from_specifier("@next/font/local"), Some(Loader::Local));
    assert_eq!(Loader::from_specifier("volt-rs/link"), None);
}

#[test]
fn builds_local_fonts() {
    let dir = std::env::temp_dir().join(format!("volt-fonts-{}", std::process::id()));
    crate::util::reset_dir(&dir).unwrap();
    std::fs::write(dir.join("Brand.woff2"), b"font").unwrap();
    let fonts = Fonts::new(Media::new(dir.join("media"), voltrs::manifest::STATIC_PREFIX), dir.join("cache"));
    let request = Request {
        loader: Loader::Local,
        family: String::new(),
        options: json!({ "src": "./Brand.woff2", "variable": "--font-brand", "weight": "700", "fallback": ["Helvetica Neue", "sans-serif"] }),
        importer: dir.join("layout.tsx"),
    };
    let key = fonts.load(&request).unwrap();
    assert_eq!(fonts.load(&request).unwrap(), key);
    let font = fonts.get(&key).unwrap();
    assert!(font.css.contains("src: url(/_volt/static/media/Brand-"), "{}", font.css);
    assert!(font.css.contains("format('woff2')"));
    assert!(font.css.contains("--font-brand: '__Brand_"));
    assert!(font.css.contains("'Helvetica Neue', sans-serif"));
    let object: Value = serde_json::from_str(&font.object).unwrap();
    assert_eq!(object["style"]["fontWeight"], 700);
    assert!(object["variable"].as_str().unwrap().starts_with("__variable_"));
    assert_eq!(font.preload.len(), 1);
}
