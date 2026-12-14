use super::*;

impl Server {
    /// Whether this request is the unprefixed root that `[i18n] locale_detection` may redirect.
    pub(super) fn detects_locale(&self, ctx: &Ctx, prefix: Option<&str>, route_path: &str) -> bool {
        let i18n = &self.config.i18n;
        i18n.is_enabled()
            && i18n.locale_detection
            && prefix.is_none()
            && route_path == "/"
            && matches!(*ctx.method(), Method::GET | Method::HEAD)
    }

    /// Redirects to the canonical locale prefix (none for the default locale, the configured spelling
    /// otherwise) and, on the root, to the visitor's preferred locale.
    pub(super) fn locale_redirect(
        &self,
        ctx: &Ctx,
        prefix: Option<&str>,
        path: &str,
        route_path: &str,
        detects: bool,
    ) -> Option<Response> {
        let i18n = &self.config.i18n;
        if !i18n.is_enabled() || !matches!(*ctx.method(), Method::GET | Method::HEAD) {
            return None;
        }
        let query = ctx.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
        if let Some(locale) = prefix {
            let canonical = i18n.localize(locale, route_path);
            return (canonical != path)
                .then(|| Response::redirect(StatusCode::PERMANENT_REDIRECT, &format!("{canonical}{query}")));
        }
        if !detects {
            return None;
        }
        let preferred = self
            .chosen_locale(ctx)
            .or_else(|| ctx.header("accept-language").and_then(|header| i18n.negotiate(header)))
            .filter(|locale| *locale != i18n.default_locale)?;
        let mut response = Response::redirect(StatusCode::TEMPORARY_REDIRECT, &format!("/{preferred}{query}"))
            .header(header::CACHE_CONTROL, HeaderValue::from_static(PRIVATE_CACHE));
        vary_on_locale(&mut response);
        Some(response)
    }

    /// Locale stored in the `VOLT_LOCALE` or `NEXT_LOCALE` cookie, when it is supported.
    pub(super) fn chosen_locale(&self, ctx: &Ctx) -> Option<&str> {
        crate::config::LOCALE_COOKIES.iter().find_map(|name| self.config.i18n.find(&ctx.cookie(name)?))
    }

    /// Locale of the page that called an action: sent by the client runtime, else the referer's prefix.
    pub(super) fn caller_locale(&self, ctx: &Ctx) -> String {
        let i18n = &self.config.i18n;
        let sent = ctx.header("x-volt-locale").and_then(|locale| i18n.find(locale));
        let referer = || {
            let uri: http::Uri = ctx.header("referer")?.parse().ok()?;
            i18n.split(self.config.app_path(uri.path())?).0
        };
        sent.or_else(referer).unwrap_or(self.config.default_locale()).to_owned()
    }

    /// Redirects with 308 to the canonical form of the URL under `trailing_slash`.
    pub(super) fn normalize_slash(&self, ctx: &Ctx, path: &str) -> Option<Response> {
        if !matches!(*ctx.method(), Method::GET | Method::HEAD) || path.starts_with("/_volt/") {
            return None;
        }
        let canonical = self.config.canonical_path(ctx.path())?;
        let location = match ctx.uri().query() {
            Some(query) => format!("{canonical}?{query}"),
            None => canonical,
        };
        Some(Response::redirect(StatusCode::PERMANENT_REDIRECT, &location))
    }

    /// Redirects are produced with app paths; this resolves them against the base path once.
    pub(super) fn localize_redirect(&self, response: &mut Response) {
        let Some(location) = response.headers.get(header::LOCATION).and_then(|v| v.to_str().ok()) else {
            return;
        };
        let public = self.config.public_path(location);
        if public != location
            && let Ok(value) = HeaderValue::from_str(&public)
        {
            response.headers.insert(header::LOCATION, value);
        }
    }

    /// Applies the first matching `[[redirects]]` rule. Rules match below every locale prefix
    /// (unless `locale = false`) and send a prefixed request to the same locale's destination.
    pub(super) fn redirect(&self, path: &str) -> Option<Response> {
        let (prefix, route_path) = self.config.i18n.split(path);
        self.config.redirects.iter().find_map(|rule| {
            let localized = rule.locale && self.config.i18n.is_enabled();
            let params = RoutePattern::parse(&rule.source).matches(if localized { route_path } else { path })?;
            let mut destination = fill(&rule.destination, &params);
            if let Some(locale) = prefix.filter(|_| localized) {
                destination = self.localize_location(locale, &destination);
            }
            let status = if rule.permanent { StatusCode::PERMANENT_REDIRECT } else { StatusCode::TEMPORARY_REDIRECT };
            Some(Response::redirect(status, &destination))
        })
    }

    /// Redirect target `href` in `locale`. Targets served outside the locale prefixes (API routes,
    /// public files, SEO files) keep their path, so a German page can still redirect to `/api/logout`.
    pub(super) fn localize_location(&self, locale: &str, href: &str) -> String {
        let path = &href[..href.find(['?', '#']).unwrap_or(href.len())];
        if href.starts_with('/') && self.unlocalized(&self.rewrite(path)) {
            return href.to_owned();
        }
        self.config.i18n.localize_href(locale, href)
    }

    /// Whether an app path names an API route, a route handler, a public file or an SEO file rather than a page.
    pub(super) fn unlocalized(&self, path: &str) -> bool {
        self.apis.values().any(|router| router.find(path).is_some())
            || self.current().handler(path).is_some()
            || safe_join(&self.config.public_dir(), path).is_some_and(|file| file.is_file())
            || self.current().metadata.contains(path)
            || self.serves_seo(path)
    }

    /// Whether an SEO file is enabled in `[seo]` or built from a code metadata route.
    pub(super) fn serves_seo(&self, path: &str) -> bool {
        let seo = &self.config.seo;
        let source = self.seo_source(path).is_some();
        match path {
            "/robots.txt" => seo.robots || source,
            "/sitemap.xml" => seo.sitemap || source,
            "/llms.txt" => seo.llms,
            "/manifest.webmanifest" => source,
            seo::PROVIDERS_SITEMAP => source && registry::sitemaps().next().is_some(),
            _ => source && seo::sitemap_id(path).is_some(),
        }
    }

    pub(super) fn rewrite(&self, path: &str) -> String {
        self.config
            .rewrites
            .iter()
            .find_map(|rule| RoutePattern::parse(&rule.source).matches(path).map(|p| fill(&rule.destination, &p)))
            .unwrap_or_else(|| path.to_owned())
    }
}
