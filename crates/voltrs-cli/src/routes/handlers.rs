//! Route handlers (`route.ts`) found in `app/`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use voltrs::router::RoutePattern;

use super::*;

/// A route handler: `route.(ts|tsx|js|jsx)` exporting functions named after HTTP methods.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Handler {
    /// URL pattern, e.g. `/api/posts/[id]`.
    pub id: String,
    pub file: PathBuf,
    /// A metadata image script (`opengraph-image.tsx`, ...): its default export answers `GET`.
    pub image: bool,
}

/// Scans `app/` for route handlers. A folder cannot hold both a page and a handler, and a handler cannot
/// answer the URL of a page in another route group.
pub fn handlers(app_dir: Option<&Path>, routes: &[Route]) -> Result<Vec<Handler>> {
    let mut found = BTreeMap::new();
    if let Some(dir) = app_dir {
        walk_handlers(dir, &Place::root(), &mut found)?;
    }
    let handlers: Vec<&Handler> = found.values().collect();
    for (index, handler) in handlers.iter().enumerate() {
        let pattern = RoutePattern::parse(&handler.id);
        // `[id]` and `[slug]` at the same place match the same URLs under different ids.
        if let Some(other) = handlers[index + 1..].iter().find(|h| RoutePattern::parse(&h.id).same_paths(&pattern)) {
            bail!("{:?} and {:?} both answer `{}`", handler.file, other.file, handler.id);
        }
        if let Some(page) =
            routes.iter().find(|r| r.intercept.is_none() && RoutePattern::parse(&r.id).same_paths(&pattern))
        {
            bail!("{:?} and the page {:?} both answer `{}`", handler.file, page.page, handler.id);
        }
    }
    Ok(found.into_values().collect())
}

pub(super) fn walk_handlers(dir: &Path, place: &Place, found: &mut BTreeMap<String, Handler>) -> Result<()> {
    // `.tsx` and `.jsx` as in Next.js, where `ImageResponse` handlers are usually written in JSX.
    if let Some(file) = EXTENSIONS.iter().map(|ext| dir.join(format!("route.{ext}"))).find(|p| p.is_file()) {
        if let Some(page) = find_file(dir, "page") {
            bail!(
                "{} and {} are in the same folder: a URL is either a page or a route handler",
                page.display(),
                file.display()
            );
        }
        let id = place.route_id();
        if let Some(existing) = found.insert(id.clone(), Handler { id: id.clone(), file: file.clone(), image: false }) {
            bail!("two route handlers resolve to `{id}`: {:?} and {:?}", existing.file, file);
        }
    }
    for file in sorted(dir)?.into_iter().filter(|p| p.is_file() && crate::metadata::is_image_script(p)) {
        let stem = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let id = RoutePattern::parse(&format!("{}/{stem}", place.route_id().trim_end_matches('/'))).as_str().to_owned();
        if let Some(existing) = found.insert(id.clone(), Handler { id: id.clone(), file: file.clone(), image: true }) {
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
