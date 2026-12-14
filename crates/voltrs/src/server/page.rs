use super::*;

impl Server {
    pub(super) async fn page(self: &Arc<Self>, ctx: &Ctx, path: &str) -> Reply {
        if *ctx.method() == Method::POST
            && let Some(form) = permalink_form(ctx)
            && let Some(name) = form.marker().action.clone()
        {
            let page = ctx.config().app_path(ctx.uri().path()).unwrap_or(path);
            let page = match ctx.uri().query() {
                Some(query) => format!("{page}?{query}"),
                None => page.to_owned(),
            };
            return self.run_action(ctx, &name, Some(form), Some(&page)).await.into();
        }
        if matches!(*ctx.method(), Method::GET | Method::HEAD)
            && let Some(flash) = ActionFlash::take(ctx)
        {
            return self.flash_page(ctx, path, flash).await;
        }
        self.serve_page(ctx, path).await.into()
    }

    /// Renders a page for one visitor with the result of their no-JavaScript action submission, bypassing the cache.
    pub(super) async fn flash_page(&self, ctx: &Ctx, path: &str, flash: Value) -> Reply {
        let build = self.current();
        let search = ctx.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
        let mut page = match self.resolve_page(ctx, path, &search).await {
            Resolved::Page(mut state) => {
                state.action = Some(flash);
                self.render(&build, *state, self.mode(Some(ctx), false)).await
            }
            Resolved::Redirect(status, location) => return Response::redirect(status, &location).into(),
        };
        page.response.headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(PRIVATE_CACHE));
        page.into()
    }

    /// Streams unless the page is shared (cached, prerendered), has no visitor, the visitor is a crawler,
    /// or streaming is off.
    pub(super) fn mode(&self, ctx: Option<&Ctx>, shared: bool) -> RenderMode {
        if !self.config.server.streaming {
            return RenderMode::String;
        }
        let Some(ctx) = ctx.filter(|_| !shared) else {
            return RenderMode::Complete;
        };
        let agent = ctx.header("user-agent").unwrap_or_default();
        if self.bots.as_ref().is_some_and(|bots| bots.is_match(agent)) {
            RenderMode::Complete
        } else {
            RenderMode::Stream
        }
    }

    pub(super) async fn serve_page(self: &Arc<Self>, ctx: &Ctx, path: &str) -> Page {
        if !matches!(*ctx.method(), Method::GET | Method::HEAD) {
            return Response::text("Method Not Allowed").status(StatusCode::METHOD_NOT_ALLOWED).into();
        }
        let build = self.current();
        let entry = build.entry(path);
        let is_static = entry.is_some_and(|e| self.is_static_route(e));
        // `getStaticProps` and `force-static` pages cannot see the query, so one entry per pathname serves
        // every query string.
        let (query, search) = if is_static || entry.is_some_and(|e| e.force_static) {
            ("", String::new())
        } else {
            (ctx.query_string(), ctx.uri().query().map(|q| format!("?{q}")).unwrap_or_default())
        };
        let cacheable = !self.dev && entry.is_some_and(|e| e.is_cached() || is_static);
        if !cacheable {
            return self.generate(ctx, &build, path, &search, self.mode(Some(ctx), false)).await;
        }
        let key = cache::key(path, query, ctx.locale());
        match self.cache.get(&key) {
            Lookup::Fresh(page) => return page.into(),
            Lookup::Stale { page, refresh } => {
                if refresh {
                    self.refresh(key, path.to_owned(), search, ctx.locale().to_owned());
                }
                return page.into();
            }
            Lookup::Miss => {}
        }
        let ticket = self.cache.ticket();
        let page = self.generate(ctx, &build, path, &search, self.mode(Some(ctx), true)).await;
        if page.response.status == StatusCode::OK && !page.incomplete && !page.hints.dynamic {
            self.cache.put(key, &page.cached(ctx), Self::ttl(&build, path, &page), ticket);
        }
        page
    }

    /// Cache lifetime of a rendered page: `revalidate` from `getStaticProps`, else from the route.
    pub(super) fn ttl(build: &Build, path: &str, page: &Page) -> Option<Duration> {
        page.hints.revalidate.or_else(|| build.entry(path).and_then(|e| e.revalidate)).map(Duration::from_secs)
    }

    /// Regenerates a stale page in the background while the stale copy keeps being served.
    pub(super) fn refresh(self: &Arc<Self>, key: String, path: String, search: String, locale: String) {
        let server = self.clone();
        tokio::spawn(async move {
            let ctx = server.synthetic(&format!("{}{search}", server.config.i18n.localize(&locale, &path)));
            let build = server.current();
            let ticket = server.cache.ticket();
            let page = server.generate(&ctx, &build, &path, &search, server.mode(None, true)).await;
            match page.response.status {
                StatusCode::OK if !page.incomplete && !page.hints.dynamic => {
                    server.cache.put(key, &page.cached(&ctx), Self::ttl(&build, &path, &page), ticket)
                }
                StatusCode::NOT_FOUND => server.cache.remove(&key),
                status => {
                    log::warn(&format!("revalidating {path} returned {status}; serving the stale page"));
                    server.cache.release(&key);
                }
            }
        });
    }

    /// Resolves and renders a page without consulting the cache.
    pub(super) async fn generate(&self, ctx: &Ctx, build: &Build, path: &str, search: &str, mode: RenderMode) -> Page {
        match self.resolve_page(ctx, path, search).await {
            Resolved::Page(state) => self.render(build, *state, mode).await,
            Resolved::Redirect(status, location) => Response::redirect(status, &location).into(),
        }
    }

    /// A GET request without headers for a localized app path, used for prerendering and background regeneration.
    pub(super) fn synthetic(&self, app_path: &str) -> Ctx {
        let pathname = app_path.split_once('?').map_or(app_path, |(path, _)| path);
        let locale = self.config.split_locale(pathname).0.to_owned();
        let request = RequestParts {
            method: Method::GET,
            uri: self.config.public_path(app_path).parse().unwrap_or_default(),
            headers: http::HeaderMap::new(),
            body: Bytes::new(),
            remote: None,
            started: Instant::now(),
        };
        Ctx::new(request, self.state.clone(), self.config.clone(), self.cache.clone()).with_locale(&locale)
    }

    /// Renders one concrete path (with its locale prefix) ahead of time, with the route data the client navigates with.
    pub(crate) async fn prerender(&self, path: &str) -> Prerendered {
        let ctx = self.synthetic(path);
        let build = self.current();
        match self.resolve_page(&ctx, self.config.split_locale(path).1, "").await {
            Resolved::Page(mut state) => {
                let page = self.render(&build, (*state).clone(), self.mode(None, true)).await;
                if let Some(data) = page.data {
                    state.data = data;
                }
                state.tags = ctx.cache_tags();
                // A page that timed out at build time, or that reads the request, is left to be rendered on request.
                let deferred = page.incomplete || page.hints.dynamic;
                let status = if deferred { StatusCode::SERVICE_UNAVAILABLE } else { page.response.status };
                Prerendered {
                    path: path.to_owned(),
                    status,
                    html: String::from_utf8_lossy(&page.response.body).into_owned(),
                    data: serde_json::to_string(&state).unwrap_or_default(),
                    revalidate: page.hints.revalidate,
                }
            }
            Resolved::Redirect(status, location) => Prerendered {
                path: path.to_owned(),
                status,
                html: String::new(),
                data: json!({ "redirect": location }).to_string(),
                revalidate: None,
            },
        }
    }

    /// Renders the not-found page, written as `404.html` by `volt export`.
    pub(crate) async fn prerender_not_found(&self) -> Prerendered {
        let path = "/404";
        let state = self.failure_state(path, "", &Error::not_found());
        let data = serde_json::to_string(&state).unwrap_or_default();
        let page = self.render(&self.current(), state, self.mode(None, true)).await;
        let html = String::from_utf8_lossy(&page.response.body).into_owned();
        Prerendered { path: path.to_owned(), status: page.response.status, html, data, revalidate: None }
    }

    /// `robots.txt`, `sitemap.xml`, `llms.txt` and `manifest.webmanifest`, as enabled in `[seo]` or defined in `app/`.
    pub(crate) async fn generated_files(&self) -> Vec<(String, Bytes)> {
        let ctx = self.synthetic("/");
        let mut files = Vec::new();
        // Each file's request path and its name on disk: split sitemap ids are percent-encoded in the URL only.
        let mut names: Vec<(String, String)> =
            ["/robots.txt", "/sitemap.xml", seo::PROVIDERS_SITEMAP, "/llms.txt", "/manifest.webmanifest"]
                .map(|path| (path.to_owned(), path[1..].to_owned()))
                .into();
        if self.seo_source("/sitemap.xml").is_some()
            && let Ok(MetadataOutput { ids: Some(ids), .. }) = self.metadata_route(MetadataRoute::Sitemap, None).await
        {
            names.extend(ids.iter().filter(|id| !id.contains(['/', '\\']) && !id.chars().any(char::is_control)).map(
                |id| {
                    let encoded = percent_encoding::utf8_percent_encode(id, percent_encoding::NON_ALPHANUMERIC);
                    (format!("/sitemap/{encoded}.xml"), format!("sitemap/{id}.xml"))
                },
            ));
        }
        for (path, file) in names {
            if let Some(response) = self.seo(&ctx, &path).await.filter(|r| r.status == StatusCode::OK) {
                files.push((file, response.body));
            }
        }
        files
    }
}
