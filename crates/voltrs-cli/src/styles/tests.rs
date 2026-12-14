use super::*;

fn styles(root: &Path) -> Styles {
    Styles {
        root: root.to_path_buf(),
        node_modules: root.join("node_modules"),
        media: Media::new(root.join("media"), voltrs::manifest::STATIC_PREFIX),
        browsers: Browsers::from_browserslist(DEFAULT_BROWSERS).unwrap(),
        modules: Mutex::default(),
    }
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("volt-styles-{name}-{}", std::process::id()));
    crate::util::reset_dir(&dir).unwrap();
    dir
}

#[test]
fn detects_modules() {
    assert!(is_module(Path::new("/a/card.module.css")));
    assert!(is_module(Path::new("/a/card.module.scss")));
    assert!(!is_module(Path::new("/a/globals.css")));
}

#[test]
fn compiles_modules_with_composes() {
    let dir = temp("modules");
    std::fs::write(
        dir.join("card.module.scss"),
        "$c: red;\n.base { color: $c; }\n.title { composes: base; composes: x from './other.module.css'; }\n",
    )
    .unwrap();
    let module = styles(&dir).module(&dir.join("card.module.scss")).unwrap();
    assert!(module.css.contains("color: red"), "{}", module.css);
    let title = &module.exports["title"];
    assert!(matches!(&title[0], ClassPart::Name(n) if n.starts_with("card-module__title__")));
    assert!(title.contains(&ClassPart::Import { specifier: "./other.module.css".into(), name: "x".into() }));
    assert!(title.iter().any(|p| matches!(p, ClassPart::Name(n) if n.starts_with("card-module__base__"))));
}

#[test]
fn inlines_imports_and_copies_urls() {
    let dir = temp("urls");
    std::fs::create_dir_all(dir.join("styles/img")).unwrap();
    std::fs::write(dir.join("styles/img/dot.png"), b"png").unwrap();
    std::fs::write(dir.join("styles/part.css"), ".part { background: url(./img/dot.png?v=1); }").unwrap();
    std::fs::write(dir.join("main.css"), "@import './styles/part.css';\n.main { background: url(\"/x.png\"); }")
        .unwrap();
    let css = styles(&dir).global(&dir.join("main.css")).unwrap();
    assert!(css.contains("/_volt/static/media/dot-"), "{css}");
    assert!(css.contains("?v=1"), "{css}");
    assert!(css.contains("\"/x.png\""), "{css}");
    assert!(dir.join("media").read_dir().unwrap().count() == 1);
}

#[test]
fn inlines_css_imported_from_sass_and_modules() {
    let dir = temp("sass-imports");
    std::fs::create_dir_all(dir.join("parts/img")).unwrap();
    std::fs::write(dir.join("parts/img/p.png"), b"png").unwrap();
    std::fs::write(dir.join("parts/_bg.scss"), ".partbg { background: url(\"./img/p.png\"); }").unwrap();
    std::fs::write(dir.join("parts/plain.css"), ".plain { color: green; }").unwrap();
    std::fs::write(dir.join("shared.css"), ".shared { color: olive; }").unwrap();
    std::fs::write(
        dir.join("globals.scss"),
        "@use \"./parts/bg\";\n@import \"./parts/plain.css\";\n@import url(\"https://f.test/a.css\");\n.g { color: red; }",
    )
    .unwrap();
    std::fs::write(dir.join("card.module.css"), "@import \"./shared.css\" screen;\n.card { color: blue; }").unwrap();
    let styles = styles(&dir);
    let global = styles.global(&dir.join("globals.scss")).unwrap();
    assert!(global.contains(".plain"), "{global}");
    assert!(global.contains("/_volt/static/media/p-"), "{global}");
    assert!(global.contains("@import \"https://f.test/a.css\""), "{global}");
    let module = styles.module(&dir.join("card.module.css")).unwrap();
    assert!(module.css.contains("@media screen"), "{}", module.css);
    assert!(module.css.contains(".shared"), "{}", module.css);
    let combined = styles.finish(&format!("{module}\n{global}", module = module.css), true).unwrap();
    assert!(combined.starts_with("@import \"https://f.test/a.css\""), "{combined}");
}

#[test]
fn finishes_with_prefixes_and_minification() {
    let dir = temp("finish");
    let css = styles(&dir).finish(".a {\n  user-select: none;\n  .b { color: #ff0000; }\n}\n", true).unwrap();
    assert!(css.contains("-webkit-user-select:none"), "{css}");
    assert!(css.contains(".a .b{color:red}"), "{css}");
    assert!(!css.contains('\n'));
}

#[test]
fn reads_browserslist() {
    let dir = temp("browserslist");
    assert_eq!(browserslist(&dir).len(), DEFAULT_BROWSERS.len());
    std::fs::write(dir.join("package.json"), r#"{"browserslist":["last 1 chrome version"]}"#).unwrap();
    assert_eq!(browserslist(&dir), vec!["last 1 chrome version".to_owned()]);
}
