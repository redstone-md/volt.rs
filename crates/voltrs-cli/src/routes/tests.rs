use super::*;

fn fixture(name: &str, files: &[&str]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("volt-routes-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for file in files {
        let path = dir.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "").unwrap();
    }
    dir
}

#[test]
fn scans_app_dir() {
    let dir = fixture(
        "app",
        &[
            "layout.tsx",
            "page.tsx",
            "(site)/about/page.tsx",
            "blog/[slug]/page.tsx",
            "blog/layout.tsx",
            "_lib/page.tsx",
        ],
    );
    let routes = scan(Some(&dir), None).unwrap();
    let ids: Vec<&str> = routes.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, vec!["/", "/about", "/blog/[slug]", NOT_FOUND, ERROR]);
    let blog = routes.iter().find(|r| r.id == "/blog/[slug]").unwrap();
    assert_eq!(blog.segments.len(), 2);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn collects_segment_paths_metadata_files_and_global_error() {
    let dir = fixture(
        "conventions",
        &[
            "page.tsx",
            "icon.png",
            "global-error.tsx",
            "(shop)/cart/page.tsx",
            "blog/opengraph-image.png",
            "blog/[slug]/page.tsx",
        ],
    );
    let routes = scan(Some(&dir), None).unwrap();
    let route = |id: &str| routes.iter().find(|r| r.id == id).unwrap();
    let home = route("/");
    assert_eq!(home.files.len(), 1);
    assert!(home.segments[0].files.is_empty());
    let post = route("/blog/[slug]");
    assert_eq!(post.path, vec!["blog", "[slug]"]);
    assert_eq!(post.segments.iter().map(|s| s.path.join("/")).collect::<Vec<_>>(), vec!["", "blog"]);
    assert_eq!(post.segments[1].files[0].route, "/blog/opengraph-image.png");
    assert_eq!(route("/cart").path, vec!["(shop)", "cart"]);
    let global = Some(Module::File(dir.join("global-error.tsx")));
    assert!(routes.iter().all(|r| r.global_error == global));
    let error = route(ERROR);
    assert!(error.segments.is_empty());
    assert_eq!(Some(error.page.clone()), global);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn scans_pages_dir() {
    let dir = fixture(
        "pages",
        &[
            "_app.tsx",
            "_document.tsx",
            "404.tsx",
            "index.tsx",
            "about.tsx",
            "blog/index.tsx",
            "blog/[slug].tsx",
            "docs/[...path].tsx",
            "shop/[[...rest]].tsx",
            "api/hello.ts",
            "types.d.ts",
        ],
    );
    let routes = scan(None, Some(&dir)).unwrap();
    let ids: Vec<&str> = routes.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        ids,
        vec!["/", "/about", "/blog", "/blog/[slug]", "/docs/[...path]", "/shop/[[...rest]]", NOT_FOUND, ERROR]
    );
    let app = Module::File(dir.join("_app.tsx"));
    assert!(routes.iter().all(|r| r.kind == Kind::Pages { app: app.clone() }));
    assert_eq!(routes[6].page, Module::File(dir.join("404.tsx")));
    assert_eq!(routes[7].page, Module::Builtin("PagesError"));
    assert_eq!(document(Some(&dir)), Some(Module::File(dir.join("_document.tsx"))));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn rejects_urls_in_both_routers() {
    let dir = fixture("both", &["app/about/page.tsx", "app/page.tsx", "pages/about.tsx", "pages/legacy.tsx"]);
    assert!(scan(Some(&dir.join("app")), Some(&dir.join("pages"))).is_err());
    std::fs::remove_file(dir.join("pages/about.tsx")).unwrap();
    let routes = scan(Some(&dir.join("app")), Some(&dir.join("pages"))).unwrap();
    assert!(routes.iter().find(|r| r.id == "/legacy").unwrap().is_pages());
    assert!(!routes.iter().find(|r| r.id == NOT_FOUND).unwrap().is_pages());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn scans_slots_and_interceptions() {
    let dir = fixture(
        "slots",
        &[
            "layout.tsx",
            "page.tsx",
            "@modal/default.tsx",
            "@modal/(.)photos/[id]/page.tsx",
            "photos/page.tsx",
            "photos/[id]/page.tsx",
            "dashboard/layout.tsx",
            "dashboard/page.tsx",
            "dashboard/default.tsx",
            "dashboard/@team/page.tsx",
            "dashboard/@team/default.tsx",
            "dashboard/@analytics/page.tsx",
            "dashboard/@analytics/views/page.tsx",
            "(main)/feed/page.tsx",
            "(main)/feed/(..)photos/[id]/page.tsx",
        ],
    );
    let routes = scan(Some(&dir), None).unwrap();
    let ids: Vec<&str> = routes.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        ids,
        vec![
            "/",
            "/dashboard",
            "/dashboard/views",
            "/feed",
            "/feed/(..)photos/[id]",
            "/photos",
            "/photos/[id]",
            NOT_FOUND,
            ERROR
        ]
    );
    let root = &routes[0].segments[0];
    assert_eq!(root.key, "/");
    let modal = &root.slots[0];
    assert_eq!((modal.name.as_str(), modal.key.as_str()), ("modal", "/@modal"));
    assert!(modal.default.is_some());
    assert_eq!(modal.routes[0].id, "/@modal/(.)photos/[id]");
    assert_eq!(modal.routes[0].pattern, "/photos/[id]");
    assert!(modal.routes[0].intercept);

    let dashboard = routes.iter().find(|r| r.id == "/dashboard").unwrap();
    let slots = dashboard.slots();
    let keys: Vec<(&str, &str)> = slots.iter().map(|(segment, slot)| (*segment, slot.key.as_str())).collect();
    assert!(keys.contains(&("/dashboard", "/dashboard/@analytics")));
    assert!(keys.contains(&("/dashboard", "/dashboard/@team")));
    assert!(keys.contains(&("/", "/@modal")));
    let views = routes.iter().find(|r| r.id == "/dashboard/views").unwrap();
    assert_eq!(views.fallback.as_deref(), Some("/dashboard"));
    assert_eq!(views.page, Module::File(dir.join("dashboard/default.tsx")));

    let feed = routes.iter().find(|r| r.id == "/feed/(..)photos/[id]").unwrap();
    let intercept = feed.intercept.as_ref().unwrap();
    assert_eq!((intercept.target.as_str(), intercept.scope.as_str()), ("/photos/[id]", "/(main)/feed"));
    assert_eq!(
        feed.dirs,
        vec!["/", "/(main)", "/(main)/feed", "/(main)/feed/(..)photos", "/(main)/feed/(..)photos/[id]"]
    );
    assert!(routes.iter().find(|r| r.id == "/photos/[id]").unwrap().intercept.is_none());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn pages_answer_slot_urls_before_fallbacks() {
    let dir = fixture(
        "shadow",
        &[
            "layout.tsx",
            "shop/layout.tsx",
            "shop/page.tsx",
            "shop/default.tsx",
            "shop/[slug]/page.tsx",
            "shop/@side/default.tsx",
            "shop/@side/[id]/page.tsx",
            "shop/@side/[id]/not-found.tsx",
            "shop/@side/cart/page.tsx",
            "shop/@side/[...rest]/page.tsx",
        ],
    );
    let routes = scan(Some(&dir), None).unwrap();
    let ids: Vec<&str> = routes.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, vec!["/shop", "/shop/[slug]", "/shop/cart", NOT_FOUND, ERROR]);
    assert!(routes[1].fallback.is_none());
    assert_eq!(routes[2].fallback.as_deref(), Some("/shop"));
    let side = routes[0].slots()[0].1.entry("/shop");
    let item = side.routes.iter().find(|r| r.id == "/shop/@side/[id]").unwrap();
    assert!(item.not_found && !item.error);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn scans_route_handlers() {
    let dir = fixture(
        "handlers",
        &["page.tsx", "api/route.ts", "(v1)/api/posts/[id]/route.ts", "_lib/route.ts", "about/page.tsx"],
    );
    let routes = scan(Some(&dir), None).unwrap();
    let found = handlers(Some(&dir), &routes).unwrap();
    let ids: Vec<&str> = found.iter().map(|h| h.id.as_str()).collect();
    assert_eq!(ids, vec!["/api", "/api/posts/[id]"]);
    std::fs::write(dir.join("about/route.ts"), "").unwrap();
    assert!(handlers(Some(&dir), &routes).is_err());
    std::fs::remove_file(dir.join("about/route.ts")).unwrap();
    std::fs::create_dir_all(dir.join("(other)/about")).unwrap();
    std::fs::write(dir.join("(other)/about/route.js"), "").unwrap();
    assert!(handlers(Some(&dir), &routes).is_err());
    std::fs::remove_dir_all(dir.join("(other)")).unwrap();
    // Image scripts under dynamic folders with different param names answer the same URLs.
    for folder in ["(a)/blog/[id]", "(b)/blog/[slug]"] {
        std::fs::create_dir_all(dir.join(folder)).unwrap();
        std::fs::write(dir.join(folder).join("opengraph-image.tsx"), "").unwrap();
    }
    assert!(handlers(Some(&dir), &routes).is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn reads_interception_markers() {
    assert_eq!(interception("(.)photo"), Some((Some(0), "photo")));
    assert_eq!(interception("(..)(..)photo"), Some((Some(2), "photo")));
    assert_eq!(interception("(...)photo"), Some((None, "photo")));
    assert_eq!(interception("(group)"), None);
    assert!(Place::root().child("a").unwrap().child("(..)(..)b").is_err());
}
