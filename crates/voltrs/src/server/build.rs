use super::*;

/// A loaded build: manifest, page routes, intercepting routes, slots, static assets and `app/` metadata files.
pub(super) struct Build {
    pub(super) manifest: Manifest,
    pub(super) pages: Router<usize>,
    /// Routes that only exist in slots and render the `default` page of their layout, tried after `pages`.
    pub(super) fallbacks: Router<usize>,
    /// Intercepting routes by the pattern they intercept.
    pub(super) intercepts: Router<usize>,
    pub(super) slots: Slots,
    pub(super) assets: StaticAssets,
    pub(super) metadata: MetadataAssets,
    /// Route handlers (`route.ts`) by their pattern.
    pub(super) handlers: Router<usize>,
    /// `GET` responses of `force-static` route handlers, by handler index.
    pub(super) prerendered: HashMap<usize, Response>,
    /// Paths `middleware.ts` runs on, when there is one.
    pub(super) middleware: Option<PathMatcher>,
}

impl Build {
    pub(super) fn entry(&self, path: &str) -> Option<&RouteEntry> {
        let (_, index, _) = self.pages.find(path).or_else(|| self.fallbacks.find(path))?;
        Some(&self.manifest.routes[*index])
    }

    /// The routes that `keep` selects, by their own pattern.
    pub(super) fn table(manifest: &Manifest, keep: impl Fn(&RouteEntry) -> bool) -> Router<usize> {
        manifest.routes.iter().enumerate().filter(|(_, r)| keep(r)).map(|(i, r)| (r.id.clone(), i)).collect()
    }

    pub(super) fn load(out_dir: &std::path::Path) -> Result<Self> {
        let manifest = Manifest::load(out_dir)
            .map_err(|e| Error::internal(format!("no build found in {} ({e}); run `volt build`", out_dir.display())))?;
        let pages = Self::table(&manifest, |r| r.is_page() && r.fallback.is_none());
        let fallbacks = Self::table(&manifest, |r| r.is_page() && r.fallback.is_some());
        let intercepts = manifest
            .routes
            .iter()
            .enumerate()
            .filter_map(|(i, r)| r.intercept.as_ref().map(|intercept| (intercept.target.clone(), i)))
            .collect();
        let slots = Slots::new(&manifest.slots);
        let assets = StaticAssets::load(&out_dir.join("static"), manifest.dev);
        let metadata = MetadataAssets::load(out_dir, &manifest.metadata);
        let handlers = manifest.handlers.iter().enumerate().map(|(i, h)| (h.id.clone(), i)).collect();
        let prerendered = Self::prerendered_handlers(&manifest, out_dir);
        let middleware = match &manifest.middleware {
            Some(entry) => Some(PathMatcher::new(&entry.matcher).map_err(Error::internal)?),
            None => None,
        };
        Ok(Self { manifest, pages, fallbacks, intercepts, slots, assets, metadata, handlers, prerendered, middleware })
    }

    pub(super) fn prerendered_handlers(manifest: &Manifest, out_dir: &std::path::Path) -> HashMap<usize, Response> {
        let mut out = HashMap::new();
        for (index, handler) in manifest.handlers.iter().enumerate() {
            let Some(written) = &handler.prerendered else { continue };
            let Ok(body) = std::fs::read(out_dir.join(&written.file)) else {
                log::warn(&format!("missing prerendered response of {}", handler.id));
                continue;
            };
            let mut response = Response::new(StatusCode::from_u16(written.status).unwrap_or(StatusCode::OK), body);
            for (name, value) in &written.headers {
                if let (Ok(name), Ok(value)) = (header::HeaderName::try_from(name), HeaderValue::try_from(value)) {
                    response.headers.append(name, value);
                }
            }
            out.insert(index, response);
        }
        out
    }

    /// The route handler answering `path`, unless a page pattern is more specific.
    pub(super) fn handler(&self, path: &str) -> Option<(usize, Params)> {
        let (pattern, index, params) = self.handlers.find(path)?;
        if self.pages.find(path).is_some_and(|(page, _, _)| !pattern.ranks_before(page)) {
            return None;
        }
        Some((*index, params))
    }

    pub(super) fn has_route(&self, route: MetadataRoute) -> bool {
        self.manifest.metadata_routes.iter().any(|name| name == route.name())
    }
}
