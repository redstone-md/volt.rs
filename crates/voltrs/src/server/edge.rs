use super::*;

impl Server {
    pub(super) async fn api(&self, ctx: &Ctx, path: &str) -> Option<Response> {
        let method = if *ctx.method() == Method::HEAD { Method::GET } else { ctx.method().clone() };
        if let Some((_, api, params)) = self.apis.get(&method).and_then(|router| router.find(path)) {
            return Some((api.handler)(ctx.with_params(params)).await);
        }
        let allowed = self.apis.iter().any(|(_, router)| router.find(path).is_some());
        allowed.then(|| Response::text("Method Not Allowed").status(StatusCode::METHOD_NOT_ALLOWED))
    }

    /// Runs the `route.ts` handler matching `path`, or serves its prerendered `GET` response.
    pub(super) async fn route_handler(&self, ctx: &Ctx, path: &str) -> Option<Reply> {
        let build = self.current();
        let (index, params) = build.handler(path)?;
        if matches!(*ctx.method(), Method::GET | Method::HEAD)
            && let Some(response) = build.prerendered.get(&index)
        {
            return Some(response.clone().into());
        }
        let id = &build.manifest.handlers[index].id;
        let opened = match self.run_handler(ctx, id, path, &params, true) {
            Ok(events) => handlers::open(events).await,
            Err(error) => Err(error),
        };
        Some(match opened {
            Ok((response, stream)) => Reply { response, stream: stream.map(Either::Right) },
            Err(error) => {
                log::error(&format!("{} {path}: {}", ctx.method(), error.message()));
                self.script_error(&error).into()
            }
        })
    }

    /// Starts the handler of `route`; an `open` response may stream past the render deadline.
    pub(super) fn run_handler(
        &self,
        ctx: &Ctx,
        route: &str,
        path: &str,
        params: &Params,
        open: bool,
    ) -> Result<tokio::sync::mpsc::UnboundedReceiver<StreamEvent>> {
        let target = ctx.uri().path_and_query().map_or("/", |p| p.as_str()).to_owned();
        let request =
            ScriptRequest { route: Some(route), params: params.to_json(), ..ScriptRequest::new(ctx, &target, path) };
        let (payload, body) = (request.to_json()?, ctx.body().clone());
        if open {
            self.engine.stream_response("handle", payload, body)
        } else {
            self.engine.stream_with("handle", payload, body)
        }
    }

    /// Renders a `force-static` route handler's `GET` response at build time.
    pub(crate) async fn prerender_handler(&self, id: &str) -> Result<Response> {
        collect(self.run_handler(&self.synthetic(id), id, id, &Params::default(), false)?).await
    }

    pub(super) fn script_error(&self, error: &Error) -> Response {
        let message = if self.dev { error.message() } else { "Internal Server Error" };
        Response::text(message.to_owned()).status(StatusCode::INTERNAL_SERVER_ERROR)
    }

    /// Runs `middleware.ts` for `target` (an app path and query) when its matcher covers the path. Response
    /// headers it adds go to the final response; a rewrite to another origin is proxied.
    pub(super) async fn edge(&self, ctx: &Ctx, target: &str) -> Edge {
        let pass = Edge::Continue { ctx: None, target: None };
        let build = self.current();
        let Some(matcher) = build.middleware.as_ref().filter(|_| !target.starts_with("/_volt/")) else { return pass };
        let (path, query) = split_query(target);
        let lookup = |kind: ConditionKind, key: &str| match kind {
            ConditionKind::Header => ctx.header(key).map(str::to_owned),
            ConditionKind::Cookie => ctx.cookie(key),
            ConditionKind::Query => crate::form::parse_pairs(query.unwrap_or_default().as_bytes())
                .into_iter()
                .find(|(name, _)| name == key)
                .and_then(|(_, values)| values.into_iter().next()),
            ConditionKind::Host => ctx.header("host").map(hostname),
        };
        let matchers = match matcher.check(path, &lookup) {
            Verdict::No => return pass,
            Verdict::Yes => Vec::new(),
            Verdict::Ask(patterns) => patterns,
        };
        let public = self.config.public_path(target);
        let request = ScriptRequest { matchers, ..ScriptRequest::new(ctx, &public, path) };
        let response =
            match request.to_json().and_then(|json| self.engine.stream_with("middleware", json, ctx.body().clone())) {
                Ok(events) => collect(events).await,
                Err(error) => Err(error),
            };
        let response = match response {
            Ok(response) => response,
            Err(error) => {
                log::error(&format!("middleware {path}: {}", error.message()));
                return Edge::Respond(self.script_error(&error));
            }
        };
        let (rewrite, headers, request) = match Outcome::read(response) {
            Outcome::Respond(response) => return Edge::Respond(response),
            Outcome::Continue { rewrite, headers, request } => (rewrite, headers, request),
        };
        for (name, value) in &headers {
            if let Ok(value) = value.to_str() {
                ctx.set_header(name.as_str(), value);
            }
        }
        let replaced = request.map(|headers| ctx.with_request(None, Some(headers)));
        let Some(url) = rewrite else { return Edge::Continue { ctx: replaced, target: None } };
        match self.local_target(ctx, &url) {
            Some(target) => Edge::Continue { ctx: replaced, target: Some(target) },
            None => Edge::Respond(self.proxy(replaced.as_ref().unwrap_or(ctx), &url).await),
        }
    }

    /// App path and query of a same-origin URL, `None` for another origin.
    pub(super) fn local_target(&self, ctx: &Ctx, url: &str) -> Option<String> {
        let public = match url.strip_prefix(&origin(ctx)) {
            Some(rest) if rest.is_empty() || rest.starts_with(['/', '?']) => rest,
            _ if url.starts_with('/') && !url.starts_with("//") => url,
            _ => return None,
        };
        let (path, query) = split_query(public);
        let app = self.config.app_path(if path.is_empty() { "/" } else { path })?;
        Some(with_query(app, query))
    }

    /// Answers with the response of another origin, as `NextResponse.rewrite` to an external URL does.
    pub(super) async fn proxy(&self, ctx: &Ctx, url: &str) -> Response {
        let headers = ctx
            .headers()
            .iter()
            .filter(|(name, _)| *name != header::HOST && *name != header::CONNECTION)
            .filter_map(|(name, value)| Some((name.as_str().to_owned(), value.to_str().ok()?.to_owned())))
            .collect();
        let request =
            FetchRequest { url: url.to_owned(), method: ctx.method().to_string(), headers, redirect: "manual".into() };
        match self.fetcher.send(request, ctx.body().clone()).await {
            Ok((head, body)) => {
                let mut response =
                    Response::new(StatusCode::from_u16(head.status).unwrap_or(StatusCode::BAD_GATEWAY), body);
                for (name, value) in head.headers {
                    let framing = ["content-length", "transfer-encoding", "connection"].contains(&name.as_str());
                    if let (false, Ok(name), Ok(value)) =
                        (framing, header::HeaderName::try_from(name), HeaderValue::try_from(value))
                    {
                        response.headers.append(name, value);
                    }
                }
                response
            }
            Err(message) => {
                log::error(&format!("rewrite to {url}: {message}"));
                Response::text("Bad Gateway").status(StatusCode::BAD_GATEWAY)
            }
        }
    }

    /// A data request answered by middleware itself: redirects become client navigations, anything else
    /// makes the client load the document.
    pub(super) fn edge_data(&self, ctx: &Ctx, response: Response) -> Response {
        let location = response.headers.get(header::LOCATION).and_then(|v| v.to_str().ok());
        let body = match location.filter(|_| response.status.is_redirection()) {
            Some(location) => {
                json!({ "redirect": self.local_target(ctx, location).unwrap_or_else(|| location.to_owned()) })
            }
            None => json!({ "document": true }),
        };
        let mut answer = Response::json(&body).header(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
        for cookie in response.headers.get_all(header::SET_COOKIE) {
            answer.headers.append(header::SET_COOKIE, cookie.clone());
        }
        answer
    }
}
