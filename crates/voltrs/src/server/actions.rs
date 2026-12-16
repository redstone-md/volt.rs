use super::*;

impl Server {
    pub(super) async fn action(&self, ctx: &Ctx, name: &str) -> Response {
        if *ctx.method() != Method::POST {
            return Response::text("Method Not Allowed").status(StatusCode::METHOD_NOT_ALLOWED);
        }
        let ctx = &ctx.with_locale(&self.caller_locale(ctx));
        let content_type = ctx.header("content-type").unwrap_or_default();
        match FormData::from_request(content_type, ctx.body()) {
            Ok(form) => self.run_action(ctx, name, form, None).await,
            Err(error) => Error::bad_request(error.to_string()).into_response(),
        }
    }

    /// Runs an action for a JavaScript call, a form posted to its action URL, or a form posted to the
    /// page URL given as `useActionState` permalink (`page`).
    pub(super) async fn run_action(
        &self,
        ctx: &Ctx,
        name: &str,
        form: Option<FormData>,
        page: Option<&str>,
    ) -> Response {
        if !same_origin(ctx) {
            return Error::forbidden("cross-origin action call rejected").into_response();
        }
        let Some(action) = self.actions.get(name) else {
            return Error::new(StatusCode::NOT_FOUND, format!("unknown action `{name}`")).into_response();
        };
        let native = form.as_ref().filter(|_| ctx.header("x-volt-action").is_none()).map(|form| NativeForm {
            back: return_path(ctx, page.or_else(|| form.text("redirect"))),
            stateful: form.marker().stateful,
        });
        let payload = match form {
            Some(form) => Payload::Form(form),
            None => Payload::Json(ctx.body().clone()),
        };
        let result = (action.handler)(ctx.clone(), payload).await;
        // Cookies usually change what loaders return (sessions), so the client's route data is stale.
        // The server cache is shared between users and stays: one user's cookie cannot stale it.
        if ctx.sets_cookies() {
            ctx.refresh_client();
        }
        if let Some(native) = native {
            return self.form_result(ctx, name, native, result);
        }
        match result {
            Ok(data) => Response::json(&json!({ "data": data })),
            Err(error) => {
                if error.status().is_server_error() {
                    log::error(&format!("action `{name}` failed: {}", error.message()));
                }
                Response::json(&json!({ "error": error.to_json(self.dev) })).status(match error.kind() {
                    ErrorKind::Redirect(_) => StatusCode::OK,
                    _ => error.status(),
                })
            }
        }
    }

    /// Answers a no-JavaScript form submission with a redirect back to the page, carrying the result
    /// for `useActionState`. Errors of forms without it render a plain error page.
    pub(super) fn form_result(&self, ctx: &Ctx, name: &str, form: NativeForm, result: Result<Value>) -> Response {
        let error = match result {
            Ok(data) => {
                ActionFlash::data(ctx, name, &data);
                return Response::redirect(StatusCode::SEE_OTHER, &form.back);
            }
            Err(error) => error,
        };
        if let ErrorKind::Redirect(location) = error.kind() {
            return Response::redirect(StatusCode::SEE_OTHER, &self.localize_location(ctx.locale(), location));
        }
        if error.status().is_server_error() {
            log::error(&format!("action `{name}` failed: {}", error.message()));
        }
        if form.stateful && ActionFlash::error(ctx, name, &error.to_json(self.dev)) {
            return Response::redirect(StatusCode::SEE_OTHER, &form.back);
        }
        use crate::document::escape_html;
        let message = escape_html(error.client_message(self.dev));
        let fields: String = error
            .field_errors()
            .into_iter()
            .flatten()
            .flat_map(|(field, messages)| messages.iter().map(move |m| (field, m)))
            .map(|(field, m)| format!("<li><b>{}</b>: {}</li>", escape_html(field), escape_html(m)))
            .collect();
        let fields = if fields.is_empty() { fields } else { format!("<ul>{fields}</ul>") };
        Response::html(format!(
            "<!DOCTYPE html><meta charset=\"utf-8\"><title>Error</title><p>{message}</p>{fields}<p><a href=\"{}\">Back</a></p>",
            escape_html(&form.back)
        ))
        .status(error.status())
    }

    pub(super) async fn data(self: &Arc<Self>, ctx: &Ctx, target: &str) -> Response {
        let (pathname, query) = split_query(target);
        if !pathname.starts_with('/') {
            return Error::bad_request("the data path must start with `/`").into_response();
        }
        let target = &with_query(&canonical_path(pathname), query);
        let (ctx, target) = match self.edge(ctx, target).await {
            Edge::Respond(response) => return self.edge_data(ctx, response),
            Edge::Continue { ctx: replaced, target: rewritten } => {
                (replaced.unwrap_or_else(|| ctx.clone()), rewritten.unwrap_or_else(|| target.to_owned()))
            }
        };
        // Loaders read the page's URL, not the data endpoint's own `?path=` query.
        let ctx = ctx.with_request(target.parse().ok(), None);
        let (ctx, target) = (&ctx, target.as_str());
        let (pathname, search) = match target.split_once('?') {
            Some((p, s)) => (p.to_owned(), format!("?{s}")),
            None => (target.to_owned(), String::new()),
        };
        let (locale, route_path) = self.config.split_locale(&pathname);
        let ctx = &ctx.with_locale(locale);
        let pathname = self.rewrite(route_path);
        let navigation = Navigation::Soft { from: ctx.header(FROM_HEADER) };
        let resolved = match self.resolve(ctx, &pathname, &search, navigation).await {
            Ok(state) if state.retain => Ok(state),
            Ok(state) => match self.static_props(ctx, &state).await {
                Some(data) => Ok(PageState { data, ..state }),
                None => self.with_props(state).await,
            },
            Err(error) => Err(error),
        };
        match self.settle(ctx, resolved, &pathname, &search) {
            Resolved::Page(state) => {
                Response::json(&state).header(header::CACHE_CONTROL, HeaderValue::from_static("no-store"))
            }
            Resolved::Redirect(_, location) => Response::json(&json!({ "redirect": location })),
        }
    }

    /// Props of a `getStaticProps` page from the page cache, rendering the page first on a miss, so that
    /// navigations show the same data as the cached HTML.
    pub(super) async fn static_props(self: &Arc<Self>, ctx: &Ctx, state: &PageState) -> Option<Value> {
        let build = self.current();
        if self.dev || !build.manifest.route(&state.route).is_some_and(|r| self.is_static_route(r)) {
            return None;
        }
        let page = self.serve_page(ctx, &state.pathname).await;
        if page.response.status == StatusCode::OK { page.data } else { None }
    }

    /// Whether a route renders the same HTML for everyone: a `getStaticProps` page without a Rust loader.
    pub(super) fn is_static_route(&self, route: &RouteEntry) -> bool {
        route.static_props && !self.loaders.contains_key(&route.id)
    }

    /// Runs the Pages Router data functions of the resolved route for a client navigation, or renders the
    /// Server Components payload of an App Router page with `[build] rsc = true`.
    pub(super) async fn with_props(&self, mut state: PageState) -> Result<PageState> {
        let pages = self.current().manifest.route(&state.route).is_some_and(|r| r.pages);
        if !pages && !self.config.build.rsc {
            return Ok(state);
        }
        // Server Components may read the request (`headers()`, `cookies()`), which travels beside the state.
        let mut payload = serde_json::to_value(&state)?;
        if let Some(request) = &state.request {
            payload["request"] = serde_json::to_value(request.as_ref())?;
        }
        let output = self.engine.call("props", payload.to_string()).await?;
        let result: PropsResult = serde_json::from_str(&output)?;
        if result.not_found {
            return Err(Error::not_found());
        }
        if let Some(redirect) = result.redirect {
            return Err(Error::redirect(redirect.location));
        }
        state.data = result.data.unwrap_or(Value::Null);
        state.flight = result.flight;
        Ok(state)
    }
}
