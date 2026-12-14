//! The walk of `app/`: segments, slots, interception and the special routes.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use voltrs::manifest::Intercept;
use voltrs::router::RoutePattern;

use super::*;

/// Where a directory sits in `app/`: on the file system, in the URL and in the slot and interception structure.
#[derive(Debug, Clone)]
pub(super) struct Place {
    /// Path relative to `app/`, empty at the root.
    pub(super) rel: String,
    /// URL path of the directory: slot folders add nothing, interception folders rewrite it.
    pub(super) url: String,
    /// Key of the nearest directory outside slots, which scopes interceptions declared below it.
    pub(super) scope: String,
    /// Directory keys from the root of the tree (`app/` or the slot folder) to this directory.
    pub(super) dirs: Vec<String>,
    /// Directory names from `app/` to this directory, slot folders excluded.
    pub(super) path: Vec<String>,
    pub(super) in_slot: bool,
    /// Scope of the enclosing interception folder.
    pub(super) intercept: Option<String>,
}

impl Place {
    pub(super) fn root() -> Self {
        Self {
            rel: String::new(),
            url: String::new(),
            scope: "/".into(),
            dirs: vec!["/".into()],
            path: Vec::new(),
            in_slot: false,
            intercept: None,
        }
    }

    pub(super) fn key(&self) -> String {
        if self.rel.is_empty() { "/".into() } else { self.rel.clone() }
    }

    pub(super) fn slot(&self, name: &str) -> Self {
        let rel = format!("{}/@{name}", self.rel);
        Self { dirs: vec![rel.clone()], rel, in_slot: true, ..self.clone() }
    }

    pub(super) fn child(&self, name: &str) -> Result<Self> {
        let rel = format!("{}/{name}", self.rel);
        let mut dirs = self.dirs.clone();
        dirs.push(rel.clone());
        let mut path = self.path.clone();
        path.push(name.to_owned());
        let mut child = Self { rel: rel.clone(), url: format!("{}/{name}", self.url), dirs, path, ..self.clone() };
        if !self.in_slot {
            child.scope = rel.clone();
        }
        if let Some((up, rest)) = interception(name) {
            let mut base: Vec<&str> =
                self.url.split('/').filter(|s| !s.is_empty() && !(s.starts_with('(') && s.ends_with(')'))).collect();
            match up {
                Some(up) if up > base.len() => bail!("`app{rel}` intercepts above the app root"),
                Some(up) => base.truncate(base.len() - up),
                None => base.clear(),
            }
            base.push(rest);
            child.url = format!("/{}", base.join("/"));
            child.intercept = Some(self.scope.clone());
        }
        Ok(child)
    }

    pub(super) fn route_id(&self) -> String {
        let path = if self.intercept.is_some() || self.in_slot { &self.rel } else { &self.url };
        RoutePattern::parse(path).as_str().to_owned()
    }

    pub(super) fn pattern(&self) -> String {
        RoutePattern::parse(&self.url).as_str().to_owned()
    }
}

/// A not-found or error route: an explicit App Router file wins, then the Pages Router file, then a built-in.
pub(super) fn special(
    id: &str,
    app: Option<&AppDir>,
    pages: Option<&PagesDir>,
    own: impl Fn(&Segment) -> Option<Module>,
    files: &[&str],
    builtin: &'static str,
) -> Route {
    if let Some(app) = app
        && let Some(page) = own(&app.root)
    {
        return app.route(id, page);
    }
    if let Some(pages) = pages
        && let Some(page) = files.iter().find_map(|f| find(&pages.dir, f))
    {
        return pages.route(id, page);
    }
    match (app, pages) {
        (Some(app), _) => app.route(id, Module::Builtin(builtin)),
        (None, Some(pages)) => {
            pages.route(id, Module::Builtin(if builtin == "NotFound" { "PagesNotFound" } else { "PagesError" }))
        }
        (None, None) => Route::new(id, Kind::App, Vec::new(), Module::Builtin(builtin)),
    }
}

pub(super) struct AppDir {
    pub(super) dir: PathBuf,
    pub(super) root: Segment,
    pub(super) global_error: Option<Module>,
}

impl AppDir {
    pub(super) fn new(dir: &Path) -> Result<Self> {
        let mut root = Self::segment(dir, &Place::root())?;
        // `forbidden()` and `unauthorized()` always have a page to render, as in Next.js.
        root.forbidden.get_or_insert(Module::Builtin("Forbidden"));
        root.unauthorized.get_or_insert(Module::Builtin("Unauthorized"));
        if root.layout.is_none() {
            root.layout = Some(Module::Builtin("RootLayout"));
            if !root.slots.is_empty() {
                voltrs::log::warn("app/ has @slot folders but no layout.tsx to render them");
            }
        }
        Ok(Self { dir: dir.to_path_buf(), root, global_error: find(dir, "global-error") })
    }

    pub(super) fn route(&self, id: &str, page: Module) -> Route {
        let shell = Segment { layout: self.root.layout.clone(), files: self.root.files.clone(), ..Segment::default() };
        Route { global_error: self.global_error.clone(), ..Route::new(id, Kind::App, vec![shell], page) }
    }

    /// Every URL route, including those that only exist in slots and render the `default` page of their layout.
    /// A slot URL that a page answers too needs no fallback: the page renders as `children`.
    pub(super) fn scan(&self) -> Result<BTreeMap<String, Route>> {
        let mut found = Found::default();
        let mut stack = vec![self.root.clone()];
        Self::walk(&self.dir, &Place::root(), &mut stack, &mut found, &mut None)?;
        for route in found.fallbacks {
            let pattern = RoutePattern::parse(&route.id);
            let answered =
                found.routes.values().any(|r| r.intercept.is_none() && RoutePattern::parse(&r.id).same_paths(&pattern));
            if !answered {
                found.routes.insert(route.id.clone(), route);
            }
        }
        for route in found.routes.values_mut() {
            route.global_error = self.global_error.clone();
        }
        Ok(found.routes)
    }

    /// Reads the special files of a directory and scans its `@slot` folders.
    pub(super) fn segment(dir: &Path, place: &Place) -> Result<Segment> {
        let mut segment = Segment::read(dir, place)?;
        for child in sorted(dir)?.into_iter().filter(|p| p.is_dir()) {
            let name = file_name(&child);
            let Some(slot) = name.strip_prefix('@') else { continue };
            let inner = place.slot(slot);
            let mut routes = Vec::new();
            let mut stack = vec![Self::segment(&child, &inner)?];
            Self::walk(&child, &inner, &mut stack, &mut Found::default(), &mut Some(&mut routes))?;
            segment.slots.push(Slot {
                name: slot.to_owned(),
                key: inner.key(),
                default: find(&child, "default"),
                routes,
            });
        }
        if !segment.slots.is_empty() && segment.layout.is_none() && !place.rel.is_empty() {
            voltrs::log::warn(&format!("app{} has @slot folders but no layout.tsx to render them", place.rel));
        }
        Ok(segment)
    }

    /// Walks a directory tree. Pages go to `slot` inside a slot folder, otherwise to `found`.
    pub(super) fn walk(
        dir: &Path,
        place: &Place,
        stack: &mut Vec<Segment>,
        found: &mut Found,
        slot: &mut Option<&mut Vec<SlotRoute>>,
    ) -> Result<()> {
        // The page directory's own metadata files move to the route, where they take precedence.
        let segments = |stack: &[Segment]| {
            let mut segments = stack.to_vec();
            let own = segments.last_mut().map(|s| std::mem::take(&mut s.files)).unwrap_or_default();
            segments.retain(|s| !s.is_empty());
            (segments, own)
        };
        if let Some(page) = find(dir, "page") {
            let id = place.route_id();
            match slot {
                Some(routes) => routes.push(SlotRoute {
                    id,
                    pattern: place.pattern(),
                    intercept: place.intercept.is_some(),
                    dirs: place.dirs.clone(),
                    segments: segments(stack).0,
                    page,
                }),
                None => {
                    let intercept = place.intercept.clone().map(|scope| Intercept { target: place.pattern(), scope });
                    let (segments, files) = segments(stack);
                    let route = Route {
                        dirs: place.dirs.clone(),
                        path: place.path.clone(),
                        files,
                        intercept,
                        ..Route::new(&id, Kind::App, segments, page)
                    };
                    if let Some(existing) = found.routes.insert(id.clone(), route) {
                        bail!("two pages resolve to `{id}`: {:?}", existing.page);
                    }
                }
            }
        }
        if slot.is_none()
            && let Some(default) = find(dir, "default")
            && let Some(own) = stack.last()
        {
            let (segments, files) = segments(stack);
            let creates_url = |r: &&SlotRoute| !r.intercept && !RoutePattern::parse(&r.pattern).is_catch_all();
            for route in own.slots.iter().flat_map(|s| &s.routes).filter(creates_url) {
                found.fallbacks.push(Route {
                    dirs: place.dirs.clone(),
                    path: place.path.clone(),
                    files: files.clone(),
                    fallback: Some(place.key()),
                    ..Route::new(&route.pattern, Kind::App, segments.clone(), default.clone())
                });
            }
        }
        for child in sorted(dir)?.into_iter().filter(|p| p.is_dir()) {
            let name = file_name(&child);
            if skipped(&name) {
                continue;
            }
            let inner = place.child(&name)?;
            stack.push(Self::segment(&child, &inner)?);
            Self::walk(&child, &inner, stack, found, slot)?;
            stack.pop();
        }
        Ok(())
    }
}
