//! File-system routing over the `app/` (App Router) and `pages/` (Pages Router) directories.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Result, bail};

mod app;
mod handlers;
mod model;
mod pages;

use app::*;
pub use handlers::{Handler, handlers};
pub use model::*;
use pages::*;

const EXTENSIONS: [&str; 4] = ["tsx", "ts", "jsx", "js"];
pub const NOT_FOUND: &str = "/_not-found";
pub const ERROR: &str = "/_error";

fn find(dir: &Path, name: &str) -> Option<Module> {
    find_file(dir, name).map(Module::File)
}

/// The script `name.(tsx|ts|jsx|js)` in `dir`.
pub fn find_file(dir: &Path, name: &str) -> Option<PathBuf> {
    EXTENSIONS.iter().map(|ext| dir.join(format!("{name}.{ext}"))).find(|p| p.is_file())
}

fn skipped(name: &str) -> bool {
    name.starts_with('_') || name.starts_with('@') || name.starts_with('.') || name == "node_modules"
}

/// Reads an interception folder name: `(.)x`, `(..)x`, `(..)(..)x` or `(...)x` as the number of route segments
/// to go up (`None` for the root) and the remaining segment name.
fn interception(name: &str) -> Option<(Option<usize>, &str)> {
    if let Some(rest) = name.strip_prefix("(...)") {
        return Some((None, rest));
    }
    if let Some(rest) = name.strip_prefix("(.)") {
        return Some((Some(0), rest));
    }
    let mut rest = name;
    let mut up = 0;
    while let Some(next) = rest.strip_prefix("(..)") {
        rest = next;
        up += 1;
    }
    (up > 0).then_some((Some(up), rest))
}

/// Pages found while walking `app/`: URL routes, and `default` pages of layouts with slots.
#[derive(Default)]
struct Found {
    routes: BTreeMap<String, Route>,
    fallbacks: Vec<Route>,
}

/// Scans the app and pages directories into routes, adding the not-found and error pseudo routes.
pub fn scan(app_dir: Option<&Path>, pages_dir: Option<&Path>) -> Result<Vec<Route>> {
    let app = app_dir.map(AppDir::new).transpose()?;
    let pages = pages_dir.map(PagesDir::new);
    let mut found = match &app {
        Some(app) => app.scan()?,
        None => BTreeMap::new(),
    };
    if let Some(pages) = &pages {
        let mut own = BTreeMap::new();
        pages.walk(&pages.dir, "", &mut own)?;
        for (id, route) in own {
            if found.contains_key(&id) {
                bail!("`{id}` is defined in both app/ and pages/: {:?}", route.page);
            }
            found.insert(id, route);
        }
    }
    let mut routes: Vec<Route> = found.into_values().collect();
    routes.push(special(NOT_FOUND, app.as_ref(), pages.as_ref(), |s| s.not_found.clone(), &["404"], "NotFound"));
    let error = match &app {
        // Without a root `error.tsx`, failures render `global-error.tsx` in place of the whole document.
        Some(app) if app.root.error.is_none() && app.global_error.is_some() => {
            let page = app.global_error.clone().unwrap_or(Module::Builtin("ErrorPage"));
            Route { segments: Vec::new(), ..app.route(ERROR, page) }
        }
        _ => special(ERROR, app.as_ref(), pages.as_ref(), |s| s.error.clone(), &["500", "_error"], "ErrorPage"),
    };
    routes.push(error);
    Ok(routes)
}

/// The document of a Pages Router project: `pages/_document` or the built-in one.
pub fn document(pages_dir: Option<&Path>) -> Option<Module> {
    pages_dir.map(|dir| find(dir, "_document").unwrap_or(Module::Builtin("Document")))
}

fn sorted(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)?.flatten().map(|e| e.path()).collect();
    entries.sort();
    Ok(entries)
}

fn file_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

#[cfg(test)]
mod tests;
