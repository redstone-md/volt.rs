use super::*;

impl Server {
    pub(super) async fn resolve_page(&self, ctx: &Ctx, path: &str, search: &str) -> Resolved {
        let resolved = self.resolve(ctx, path, search, Navigation::Hard).await;
        let mut resolved = self.settle(ctx, resolved, path, search);
        if let Resolved::Page(state) = &mut resolved {
            state.request = Some(Arc::new(self.render_request(ctx, path)));
        }
        resolved
    }

    /// The request a render of `path` sees through `next/headers`: none for a `force-static` page.
    pub(super) fn render_request(&self, ctx: &Ctx, path: &str) -> RenderRequest {
        if self.current().entry(path).is_some_and(|entry| entry.force_static) {
            return RenderRequest { headers: Vec::new(), fixed: true };
        }
        let headers = ctx
            .headers()
            .iter()
            .filter_map(|(name, value)| Some((name.as_str().to_owned(), value.to_str().ok()?.to_owned())));
        RenderRequest { headers: headers.collect(), fixed: false }
    }

    /// Turns a loader error into a redirect or the error page state, in the request's locale.
    pub(super) fn settle(&self, ctx: &Ctx, resolved: Result<PageState>, path: &str, search: &str) -> Resolved {
        let mut state = match resolved {
            Ok(state) => state,
            Err(error) => match error.kind() {
                ErrorKind::Redirect(location) => {
                    return Resolved::Redirect(error.status(), self.localize_location(ctx.locale(), location));
                }
                _ => self.failure_state(path, search, &error),
            },
        };
        state.locale = ctx.locale().to_owned();
        Resolved::Page(Box::new(state))
    }

    /// Matches the route, runs its loader and resolves its parallel route slots.
    ///
    /// On a client navigation from a route that shares a layout with an intercepting route, the intercepting route
    /// wins: in a slot, the client keeps its page and only the slots change; otherwise it renders instead of the target.
    /// A URL that no page matches but a slot of a mounted layout does keeps the page as well; otherwise the `default`
    /// page of the layout renders, if there is one.
    pub(super) async fn resolve(
        &self,
        ctx: &Ctx,
        pathname: &str,
        search: &str,
        navigation: Navigation<'_>,
    ) -> Result<PageState> {
        let build = self.current();
        let from = match navigation {
            Navigation::Soft { from: Some(id) } => build.manifest.route(id).filter(|r| !r.segments.is_empty()),
            _ => None,
        };
        if let Some(from) = from
            && build.slots.intercepts(&from.segments, pathname)
        {
            return self.retain(ctx, &build, from, pathname, search).await;
        }
        let in_scope = |index: &usize| {
            let scope = build.manifest.routes[*index].intercept.as_ref().map(|i| &i.scope);
            from.zip(scope).is_some_and(|(from, scope)| from.segments.contains(scope))
        };
        let page = build.intercepts.find_by(pathname, in_scope).or_else(|| build.pages.find(pathname));
        if page.is_none()
            && let Some(from) = from
            && build.slots.matches(&from.segments, pathname)
        {
            return self.retain(ctx, &build, from, pathname, search).await;
        }
        let Some((_, index, params)) = page.or_else(|| build.fallbacks.find(pathname)) else {
            return Err(Error::not_found());
        };
        let entry = &build.manifest.routes[*index];
        if !self.dev && !entry.accepts(pathname) {
            return Err(Error::not_found());
        }
        // `force-static` pages render once per pathname and are shared with every visitor, so their loader
        // sees a request without query, cookies or headers, as in Next.js.
        let search = if entry.force_static { "" } else { search };
        let request = ctx;
        let synthetic;
        let ctx = if entry.force_static {
            // `pathname` has lost its locale prefix: the loader keeps the request's locale.
            synthetic = self.synthetic(pathname).with_locale(request.locale());
            &synthetic
        } else {
            ctx
        };
        let (data, denied) = match self.load(ctx, &entry.id, &params).await {
            Ok(data) => (data, None),
            Err(error) if !entry.pages && denies_access(&error) => (Value::Null, Some(error.status().as_u16())),
            Err(error) => return Err(error),
        };
        let mounted = from.map_or(&[][..], |from| &from.segments[..]);
        let slots = self.slots(ctx, &build, &entry.segments, pathname, false, mounted).await?;
        if entry.force_static {
            // Tags set on the shared request still belong to the page cached for this request.
            for tag in ctx.cache_tags() {
                request.cache_tag(&tag);
            }
        }
        let status = denied.unwrap_or(200);
        let mut state = self.state(entry.id.clone(), pathname, search, params.to_json(), data, status, None);
        state.slots = slots;
        state.denied = denied;
        Ok(state)
    }

    /// Runs the loader registered for a page or slot page, if any.
    pub(super) async fn load(&self, ctx: &Ctx, route: &str, params: &Params) -> Result<Value> {
        match self.loaders.get(route) {
            Some(loader) => (loader.handler)(ctx.with_params(params.clone())).await,
            None => Ok(Value::Null),
        }
    }

    /// What every slot of the layouts in `dirs` renders. `mounted` lists the layouts the client keeps from the
    /// view it navigates from: their unmatched slots keep what they showed. Any other slot without a match or a
    /// `default` page makes the whole page a 404, as in Next.js.
    pub(super) async fn slots(
        &self,
        ctx: &Ctx,
        build: &Build,
        dirs: &[String],
        pathname: &str,
        intercept: bool,
        mounted: &[String],
    ) -> Result<BTreeMap<String, SlotState>> {
        let mut out = BTreeMap::new();
        for slot in build.slots.resolve(dirs, pathname, intercept) {
            let state = match slot.route {
                Some((route, params)) => {
                    let (data, error) = match self.load(ctx, &route.id, &params).await {
                        Ok(data) => (data, None),
                        Err(error) => (Value::Null, Some(self.slot_error(route, pathname, error)?)),
                    };
                    SlotState { route: Some(route.id.clone()), data, params: params.to_json(), error }
                }
                None if !slot.default && !mounted.iter().any(|dir| dir == slot.segment) => {
                    return Err(Error::not_found());
                }
                None => SlotState::default(),
            };
            out.insert(slot.key.to_owned(), state);
        }
        Ok(out)
    }

    /// A slot loader failure that a `not-found` or `error` boundary inside the slot renders, or the error itself
    /// when the slot has none and the whole page fails.
    pub(super) fn slot_error(&self, route: &SlotRoute, pathname: &str, error: Error) -> Result<Value> {
        let caught = match error.kind() {
            ErrorKind::NotFound => route.not_found,
            ErrorKind::Redirect(_) => false,
            ErrorKind::Status => route.error,
        };
        if !caught {
            return Err(error);
        }
        if error.status().is_server_error() {
            log::error(&format!("{pathname} ({}): {}", route.id, error.message()));
        }
        Ok(error.to_json(self.dev))
    }

    /// A client navigation that keeps the page of `from` and only updates the slots of its layouts.
    pub(super) async fn retain(
        &self,
        ctx: &Ctx,
        build: &Build,
        from: &RouteEntry,
        pathname: &str,
        search: &str,
    ) -> Result<PageState> {
        let slots = self.slots(ctx, build, &from.segments, pathname, true, &from.segments).await?;
        let mut state = self.state(from.id.clone(), pathname, search, json!({}), Value::Null, 200, None);
        state.slots = slots;
        state.retain = true;
        Ok(state)
    }

    pub(super) fn failure_state(&self, pathname: &str, search: &str, error: &Error) -> PageState {
        if *error.kind() == ErrorKind::NotFound {
            return self.state(NOT_FOUND_ROUTE.into(), pathname, search, json!({}), Value::Null, 404, None);
        }
        if error.status().is_server_error() {
            log::error(&format!("{pathname}: {}", error.message()));
        }
        let detail = error.to_json(self.dev);
        self.state(ERROR_ROUTE.into(), pathname, search, json!({}), Value::Null, error.status().as_u16(), Some(detail))
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn state(
        &self,
        route: String,
        pathname: &str,
        search: &str,
        params: Value,
        data: Value,
        status: u16,
        error: Option<Value>,
    ) -> PageState {
        PageState {
            route,
            pathname: pathname.to_owned(),
            search: search.to_owned(),
            params,
            search_params: search_params(search),
            data,
            status,
            error,
            action: None,
            not_found: None,
            access: None,
            denied: None,
            global_error: false,
            build_id: self.current().manifest.build_id.clone(),
            site: Site { name: self.config.site.name.clone(), url: self.config.site_url().to_owned() },
            locale: self.config.default_locale().to_owned(),
            export: crate::config::is_export(),
            slots: BTreeMap::new(),
            flight: None,
            retain: false,
            tags: Vec::new(),
            request: None,
        }
    }
}

/// A 401 or 403 from an App Router loader or its guards, shown with the route's `unauthorized` or `forbidden` file.
fn denies_access(error: &Error) -> bool {
    *error.kind() == ErrorKind::Status && matches!(error.status().as_u16(), 401 | 403)
}
