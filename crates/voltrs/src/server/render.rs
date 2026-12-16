use super::*;

impl Server {
    pub(super) async fn render(&self, build: &Build, state: PageState, mode: RenderMode) -> Page {
        match self.render_once(build, &state, mode).await {
            Ok(page) => page,
            Err(error) if self.dev => {
                log::error(error.message());
                Response::html(error_overlay("Render failed", error.message(), self.config.base_path()))
                    .status(StatusCode::INTERNAL_SERVER_ERROR)
                    .into()
            }
            Err(error) => {
                log::error(&format!("render {} failed: {}", state.pathname, error.message()));
                let fallback = PageState {
                    route: ERROR_ROUTE.into(),
                    status: 500,
                    error: Some(Error::internal("render failed").to_json(false)),
                    denied: None,
                    ..state
                };
                let mode = if mode == RenderMode::Stream { RenderMode::Complete } else { mode };
                match self.render_once(build, &fallback, mode).await {
                    Ok(page) => page,
                    Err(_) => Response::html("<!DOCTYPE html><title>500</title><h1>500 Internal Server Error</h1>")
                        .status(StatusCode::INTERNAL_SERVER_ERROR)
                        .into(),
                }
            }
        }
    }

    pub(super) async fn render_once(&self, build: &Build, state: &PageState, mode: RenderMode) -> Result<Page> {
        let payload = match &state.request {
            Some(request) => {
                let mut payload = serde_json::to_value(state)?;
                payload["request"] = serde_json::to_value(request.as_ref())?;
                payload.to_string()
            }
            None => serde_json::to_string(state)?,
        };
        if mode == RenderMode::String {
            let output = self.engine.call(mode.method(), payload).await?;
            return self.buffered(build, state, &output);
        }
        let mut events = self.engine.stream(mode.method(), payload)?;
        let shell = match events.recv().await {
            Some(StreamEvent::Shell(shell)) => serde_json::from_str(&shell)?,
            // Pages Router routes and redirects answer with a complete result instead of a shell.
            Some(StreamEvent::Done(Ok(output))) => return self.buffered(build, state, &output),
            Some(StreamEvent::Done(Err(message))) => return Err(Error::internal(message)),
            Some(StreamEvent::Chunk(_)) | None => {
                return Err(Error::internal("the render stream ended before its shell"));
            }
        };
        if mode == RenderMode::Stream {
            return self.assemble(build, state, shell, Output::Streamed(events));
        }
        // The chunks are collected here rather than joined into a JavaScript string and parsed back.
        let mut html = Vec::new();
        loop {
            match events.recv().await {
                Some(StreamEvent::Chunk(chunk)) => html.extend_from_slice(&chunk),
                Some(StreamEvent::Done(Ok(_))) => break,
                Some(StreamEvent::Done(Err(message))) => return Err(Error::internal(message)),
                Some(StreamEvent::Shell(_)) | None => return Err(Error::internal("the render stream ended early")),
            }
        }
        self.assemble(build, state, shell, Output::Buffered(html))
    }

    /// Assembles a complete JSON result (`{ html, status, ... }`).
    pub(super) fn buffered(&self, build: &Build, state: &PageState, output: &str) -> Result<Page> {
        let mut rendered: Rendered = serde_json::from_str(output)?;
        let html = std::mem::take(&mut rendered.html).into_bytes();
        self.assemble(build, state, rendered, Output::Buffered(html))
    }

    /// Builds the page response around React's output, or around the stream that follows its shell.
    pub(super) fn assemble(
        &self,
        build: &Build,
        state: &PageState,
        rendered: Rendered,
        output: Output,
    ) -> Result<Page> {
        if let Some(redirect) = rendered.redirect {
            let status = StatusCode::from_u16(redirect.status).unwrap_or(StatusCode::TEMPORARY_REDIRECT);
            let location = self.localize_location(&state.locale, &redirect.location);
            return Ok(Response::redirect(status, &location).into());
        }
        let mut state = state.clone();
        state.status = rendered.status;
        if let Some(route) = rendered.route {
            state.route = route;
        }
        if let Some(data) = &rendered.data {
            state.data = data.clone();
        }
        state.not_found = rendered.not_found;
        state.access = rendered.access;
        state.global_error = rendered.global_error;
        let route = build.manifest.route(&state.route);
        let mut hints = rendered.hints;
        // A Rust loader sees the request (cookies, headers), so its output must never be shared.
        if self.loaders.contains_key(&state.route) {
            hints = CacheHints::default();
        }
        let document = Document {
            manifest: &build.manifest,
            route,
            state: &state,
            dev: self.dev,
            base_path: self.config.base_path(),
            inserted: &rendered.head,
        };
        let (html, stream) = match output {
            Output::Streamed(events) => {
                (String::new(), Some(PageStream::new(events, document.splice(), &state.pathname)))
            }
            Output::Buffered(html) => (document.render(&html), None),
        };
        let status = StatusCode::from_u16(rendered.status).unwrap_or(StatusCode::OK);
        // A 404, 403 or 401 rendered by a cached route still depends on the request.
        let shared = route.filter(|r| {
            !self.dev
                && status == StatusCode::OK
                && !rendered.incomplete
                && !r.id.starts_with("/_")
                && !hints.dynamic
                && (r.is_cached() || hints.is_static)
        });
        let cache = match shared {
            Some(route) => cache::cache_control(hints.revalidate.or(route.revalidate)),
            None => HeaderValue::from_static(PRIVATE_CACHE),
        };
        let mut response = Response::html(html).status(status).header(header::CACHE_CONTROL, cache);
        if stream.is_some() {
            // nginx buffers proxied responses by default, which would hold the shell back.
            response.headers.insert("x-accel-buffering", HeaderValue::from_static("no"));
        }
        Ok(Page { response, hints, data: rendered.data, incomplete: rendered.incomplete, stream })
    }
}
