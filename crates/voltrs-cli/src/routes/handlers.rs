//! Route handlers (`route.ts`) found in `app/`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use voltrs::router::RoutePattern;

use super::*;

/// A route handler: `route.(ts|js)` exporting functions named after HTTP methods.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Handler {
    /// URL pattern, e.g. `/api/posts/[id]`.
    pub id: String,
    pub file: PathBuf,
}

/// Scans `app/` for route handlers. A folder cannot hold both a page and a handler, and a handler cannot
/// answer the URL of a page in another route group.
pub fn handlers(app_dir: Option<&Path>, routes: &[Route]) -> Result<Vec<Handler>> {
    let mut found = BTreeMap::new();
    if let Some(dir) = app_dir {
        walk_handlers(dir, &Place::root(), &mut found)?;
    }
    for handler in found.values() {
        let pattern = RoutePattern::parse(&handler.id);
        if let Some(page) =
            routes.iter().find(|r| r.intercept.is_none() && RoutePattern::parse(&r.id).same_paths(&pattern))
        {
            bail!("{:?} and the page {:?} both answer `{}`", handler.file, page.page, handler.id);
        }
    }
    Ok(found.into_values().collect())
}

pub(super) fn walk_handlers(dir: &Path, place: &Place, found: &mut BTreeMap<String, Handler>) -> Result<()> {
    if let Some(file) = ["ts", "js"].iter().map(|ext| dir.join(format!("route.{ext}"))).find(|p| p.is_file()) {
        if let Some(page) = find_file(dir, "page") {
            bail!(
                "{} and {} are in the same folder: a URL is either a page or a route handler",
                page.display(),
                file.display()
            );
        }
        let id = place.route_id();
        if let Some(existing) = found.insert(id.clone(), Handler { id: id.clone(), file: file.clone() }) {
            bail!("two route handlers resolve to `{id}`: {:?} and {:?}", existing.file, file);
        }
    }
    for child in sorted(dir)?.into_iter().filter(|p| p.is_dir()) {
        let name = file_name(&child);
        if skipped(&name) || interception(&name).is_some() {
            continue;
        }
        walk_handlers(&child, &place.child(&name)?, found)?;
    }
    Ok(())
}
