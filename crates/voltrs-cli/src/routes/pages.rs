//! The walk of `pages/`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use voltrs::router::RoutePattern;

use super::*;

/// Files in the pages root that are not routes.
pub(super) const PAGES_SPECIAL: [&str; 5] = ["_app", "_document", "_error", "404", "500"];

pub(super) struct PagesDir {
    pub(super) dir: PathBuf,
    pub(super) app: Module,
}

impl PagesDir {
    pub(super) fn new(dir: &Path) -> Self {
        Self { dir: dir.to_path_buf(), app: find(dir, "_app").unwrap_or(Module::Builtin("PagesApp")) }
    }

    pub(super) fn route(&self, id: &str, page: Module) -> Route {
        Route::new(id, Kind::Pages { app: self.app.clone() }, Vec::new(), page)
    }

    pub(super) fn walk(&self, dir: &Path, url: &str, found: &mut BTreeMap<String, Route>) -> Result<()> {
        for path in sorted(dir)? {
            let name = file_name(&path);
            if name.starts_with('.') || name == "node_modules" {
                continue;
            }
            if path.is_dir() {
                if url.is_empty() && name == "api" {
                    voltrs::log::warn(
                        "pages/api is ignored: write app/**/route.ts handlers or Rust handlers (#[get], #[post], ...)",
                    );
                    continue;
                }
                self.walk(&path, &format!("{url}/{name}"), found)?;
                continue;
            }
            let Some((stem, ext)) = name.rsplit_once('.') else {
                continue;
            };
            if !EXTENSIONS.contains(&ext) || stem.ends_with(".d") || stem.starts_with('_') {
                continue;
            }
            if url.is_empty() && PAGES_SPECIAL.contains(&stem) {
                continue;
            }
            let route_url = if stem == "index" { url.to_owned() } else { format!("{url}/{stem}") };
            let id = RoutePattern::parse(&route_url).as_str().to_owned();
            let route = self.route(&id, Module::File(path.clone()));
            if let Some(existing) = found.insert(id.clone(), route) {
                bail!("two pages resolve to `{id}`: {:?} and {:?}", existing.page, path);
            }
        }
        Ok(())
    }
}
