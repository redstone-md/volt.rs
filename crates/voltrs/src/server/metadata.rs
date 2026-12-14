use super::*;

impl Server {
    /// `robots.txt`, `sitemap.xml`, `llms.txt` and `manifest.webmanifest`. Output built from a code metadata
    /// route is rendered once and shared, as in Next.js, until its `revalidate` time or a revalidation.
    pub(super) async fn seo(&self, ctx: &Ctx, path: &str) -> Option<Response> {
        let key = cache::key(path, "", ctx.locale());
        let shared = !self.dev && self.seo_source(path).is_some();
        if shared {
            match self.cache.get(&key) {
                Lookup::Fresh(page) | Lookup::Stale { page, refresh: false } => return Some(page.response),
                Lookup::Stale { .. } | Lookup::Miss => {}
            }
        }
        let ticket = self.cache.ticket();
        let (mut response, policy) = match self.render_seo(ctx, path).await? {
            Ok(rendered) => rendered,
            Err(error) => {
                log::error(&format!("{path}: {}", error.message()));
                (Response::text("Internal Server Error").status(StatusCode::INTERNAL_SERVER_ERROR), None)
            }
        };
        match policy {
            Some(revalidate) if response.status == StatusCode::OK => {
                response.headers.insert(header::CACHE_CONTROL, cache::cache_control(revalidate));
                let page = CachedPage { response: response.clone(), data: None, tags: ctx.cache_tags() };
                self.cache.put(key, &page, revalidate.map(Duration::from_secs), ticket);
            }
            _ if shared => self.cache.release(&key),
            _ => {}
        }
        Some(response)
    }

    /// The code metadata route an SEO file is built from: `sitemap.ts` also feeds `llms.txt`.
    pub(super) fn seo_source(&self, path: &str) -> Option<MetadataRoute> {
        let route = match path {
            "/llms.txt" if self.config.seo.llms => MetadataRoute::Sitemap,
            seo::PROVIDERS_SITEMAP => MetadataRoute::Sitemap,
            _ if seo::sitemap_id(path).is_some() => MetadataRoute::Sitemap,
            _ => MetadataRoute::from_path(path)?,
        };
        self.current().has_route(route).then_some(route)
    }

    /// Renders an SEO file, with `Some(revalidate)` when the output may be shared with every visitor.
    pub(super) async fn render_seo(&self, ctx: &Ctx, path: &str) -> Option<Result<(Response, Option<Option<u64>>)>> {
        if !self.serves_seo(path) {
            return None;
        }
        let source = self.seo_source(path);
        let id = seo::sitemap_id(path);
        let id = id.as_deref();
        let output = match source {
            Some(route) => match self.metadata_route(route, id).await {
                Ok(output) => Some(output),
                Err(error) => return Some(Err(error)),
            },
            None => None,
        };
        let policy = output.as_ref().filter(|o| !o.dynamic && !self.dev).map(|o| o.revalidate);
        // A shared file must not depend on the visitor, so `#[sitemap]` providers then see a bare request.
        let request = ctx;
        let synthetic;
        let ctx = match policy {
            Some(_) => {
                synthetic = self.synthetic(path);
                &synthetic
            }
            None => ctx,
        };
        // An empty `generateSitemaps` result serves one ordinary sitemap, so `#[sitemap]` providers stay listed.
        let (value, ids) = output.map_or((None, None), |o| (Some(o.value), o.ids.filter(|ids| !ids.is_empty())));
        let response = match path {
            "/sitemap.xml" if let Some(ids) = &ids => Ok(Response::with_type(
                StatusCode::OK,
                "application/xml",
                seo::sitemap_index(&self.config, ids, registry::sitemaps().next().is_some()),
            )),
            _ if path == seo::PROVIDERS_SITEMAP || id.is_some() => {
                let entries = match ids.as_deref() {
                    Some(_) if path == seo::PROVIDERS_SITEMAP => {
                        self.sitemap_entries(ctx, Some(Value::Array(Vec::new())), true).await
                    }
                    Some(known) if known.iter().any(|known| Some(known.as_str()) == id) => {
                        self.sitemap_entries(ctx, value, false).await
                    }
                    _ => return Some(Ok((not_found_text(), None))),
                };
                entries.map(|entries| {
                    let xml = seo::sitemap(&self.config, &entries);
                    // Counted after rendering, which lists each entry once per locale.
                    let urls = xml.matches("<url>").count();
                    if urls > seo::SITEMAP_LIMIT {
                        log::warn(&format!("{path} lists {urls} URLs, over the sitemap limit of 50,000"));
                    }
                    Response::with_type(StatusCode::OK, "application/xml", xml)
                })
            }
            "/llms.txt" if let Some(ids) = ids => self
                .split_sitemap_entries(ctx, &ids)
                .await
                .map(|entries| Response::text(seo::llms(&self.config, &entries))),
            "/robots.txt" => match value {
                Some(value) => serde_json::from_value::<Robots>(value)
                    .map(|robots| Response::text(robots.render()))
                    .map_err(Error::from),
                None => Ok(Response::text(seo::robots(&self.config))),
            },
            "/manifest.webmanifest" => Ok(Response::with_type(
                StatusCode::OK,
                "application/manifest+json",
                value.unwrap_or_default().to_string(),
            )),
            "/sitemap.xml" => self.sitemap_entries(ctx, value, true).await.map(|entries| {
                Response::with_type(StatusCode::OK, "application/xml", seo::sitemap(&self.config, &entries))
            }),
            _ => self
                .sitemap_entries(ctx, value, true)
                .await
                .map(|entries| Response::text(seo::llms(&self.config, &entries))),
        };
        if policy.is_some() {
            // Tags the providers set on the bare request belong to the file cached for this one.
            for tag in ctx.cache_tags() {
                request.cache_tag(&tag);
            }
        }
        Some(response.map(|response| (response, policy)))
    }

    /// Evaluates the default export of `app/sitemap.ts`, `app/robots.ts` or `app/manifest.ts`.
    /// `id` picks one of the sitemaps that `generateSitemaps` splits off.
    pub(super) async fn metadata_route(&self, route: MetadataRoute, id: Option<&str>) -> Result<MetadataOutput> {
        let payload = match id {
            Some(id) => json!({ "name": route.name(), "id": id }).to_string(),
            None => route.name().to_owned(),
        };
        let output = self.engine.call("metadataRoute", payload).await?;
        Ok(serde_json::from_str(&output)?)
    }

    /// Every URL of a sitemap split by `generateSitemaps`, for `llms.txt`.
    pub(super) async fn split_sitemap_entries(&self, ctx: &Ctx, ids: &[String]) -> Result<Vec<SitemapEntry>> {
        let mut entries = Vec::new();
        for id in ids {
            let output = self.metadata_route(MetadataRoute::Sitemap, Some(id)).await?;
            entries.extend(serde_json::from_value::<Vec<SitemapEntry>>(output.value)?);
        }
        entries.extend(self.sitemap_entries(ctx, Some(Value::Array(Vec::new())), true).await?);
        Ok(entries)
    }

    /// Sitemap URLs: the output of `app/sitemap.ts` when present, else every known path, followed by the
    /// `#[sitemap]` providers when `providers` is set.
    pub(super) async fn sitemap_entries(
        &self,
        ctx: &Ctx,
        code: Option<Value>,
        providers: bool,
    ) -> Result<Vec<SitemapEntry>> {
        let build = self.current();
        let mut entries: Vec<SitemapEntry> = Vec::new();
        if let Some(code) = code {
            entries = serde_json::from_value(code)?;
        } else {
            for route in build.manifest.routes.iter().filter(|r| r.is_page()) {
                if !route.paths.is_empty() {
                    entries.extend(route.paths.iter().map(|p| SitemapEntry::new(p.clone())));
                } else if !RoutePattern::parse(&route.id).is_dynamic() {
                    entries.push(SitemapEntry::new(route.id.clone()));
                }
            }
        }
        for provider in registry::sitemaps().filter(|_| providers) {
            match (provider.handler)(ctx.clone()).await {
                Ok(more) => entries.extend(more),
                Err(error) => log::error(&format!("sitemap provider failed: {}", error.message())),
            }
        }
        Ok(entries)
    }
}
