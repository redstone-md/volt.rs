use super::*;

impl Server {
    pub async fn handle(self: Arc<Self>, request: hyper::Request<Incoming>, remote: SocketAddr) -> HyperResponse {
        let started = Instant::now();
        let (parts, body) = request.into_parts();
        let method = parts.method.clone();
        let path = parts.uri.path().to_owned();

        if self.dev
            && self.config.app_path(&path) == Some("/_volt/hmr")
            && let Some(hub) = &self.hub
        {
            return sse(hub.subscribe());
        }

        let body = match Limited::new(body, self.config.server.body_limit()).collect().await {
            Ok(collected) => collected.to_bytes(),
            Err(_) => {
                return finish(Response::text("Payload Too Large").status(StatusCode::PAYLOAD_TOO_LARGE).into());
            }
        };
        let accept = parts.headers.clone();
        let request = RequestParts {
            method: parts.method,
            uri: parts.uri,
            headers: parts.headers,
            body,
            remote: Some(remote),
            started,
        };
        let ctx = Ctx::new(request, self.state.clone(), self.config.clone(), self.cache.clone());

        let mut reply = self.dispatch(&ctx).await;
        ctx.take_response().apply(&mut reply.response);
        self.localize_redirect(&mut reply.response);
        self.decorate(&mut reply, &accept);
        if self.dev && !path.starts_with(&self.config.static_prefix()) {
            log::request(method.as_str(), &path, reply.response.status.as_u16(), started.elapsed());
        }
        finish(reply)
    }

    pub(super) async fn dispatch(self: &Arc<Self>, ctx: &Ctx) -> Reply {
        let Some(raw) = self.config.app_path(ctx.path()) else {
            return not_found_text().into();
        };
        if let Some(response) = self.normalize_slash(ctx, raw) {
            return response.into();
        }
        // Everything below, Rust and TypeScript middleware included, reads the one spelling the router resolves.
        let path = canonical_path(raw);
        let canonical;
        let ctx = if path == raw {
            ctx
        } else {
            let uri = self.config.public_path(&with_query(&path, ctx.uri().query())).parse().ok();
            canonical = ctx.with_request(uri, None);
            &canonical
        };
        if let Some(response) = self.redirect(&path) {
            return response.into();
        }
        let localized = ctx.with_locale(self.config.split_locale(&path).0);
        for middleware in &self.middleware {
            if let Some(response) = middleware(localized.clone()).await {
                return response.into();
            }
        }
        if let Some(asset) = path.strip_prefix(STATIC_PREFIX) {
            return self.current().assets.serve(asset, ctx.headers()).unwrap_or_else(not_found_text).into();
        }
        if let Some(name) = path.strip_prefix("/_volt/action/") {
            return self.action(ctx, name).await.into();
        }
        if path == "/_volt/data" {
            return self.data(ctx, &ctx.query_param("path").unwrap_or_else(|| "/".into())).await.into();
        }
        if let Some(stem) = path.strip_prefix("/_volt/data/").and_then(|p| p.strip_suffix(".json")) {
            let pathname = if stem == "index" { "/".to_owned() } else { format!("/{stem}") };
            let target = match ctx.uri().query() {
                Some(query) => format!("{pathname}?{query}"),
                None => pathname,
            };
            return self.data(ctx, &target).await.into();
        }
        #[cfg(feature = "images")]
        if path == "/_volt/image" && self.config.images.optimize {
            return self.images.serve(ctx.query_string(), ctx.headers()).await.into();
        }
        if let Some(error) = self.failure.read().ok().and_then(|f| f.clone()) {
            return Response::html(error_overlay("Build failed", &error, self.config.base_path()))
                .status(StatusCode::INTERNAL_SERVER_ERROR)
                .into();
        }
        // `spelled` is the path as requested, which the locale redirect compares with its canonical form.
        let (ctx, path, spelled) = match self.edge(ctx, &with_query(&path, ctx.uri().query())).await {
            Edge::Respond(response) => return response.into(),
            Edge::Continue { ctx: replaced, target } => {
                let ctx = replaced.unwrap_or_else(|| ctx.clone());
                match target {
                    Some(target) => {
                        let uri = self.config.public_path(&target).parse().ok();
                        let path = split_query(&target).0.to_owned();
                        (ctx.with_request(uri, None), path.clone(), path)
                    }
                    None => (ctx, path, raw.to_owned()),
                }
            }
        };
        let ctx = &ctx;
        let (prefix, route_path) = self.config.i18n.split(&path);
        let detects = self.detects_locale(ctx, prefix, route_path);
        if let Some(response) = self.locale_redirect(ctx, prefix, &spelled, route_path, detects) {
            return response.into();
        }
        let ctx = &ctx.with_locale(prefix.unwrap_or(self.config.default_locale()));
        let path = self.rewrite(route_path);
        // API routes, metadata files, public files and SEO files live outside the locale prefixes; below a prefix
        // they still answer when no page matches, so a localized link to `/api/x` or `/file.pdf` works.
        if prefix.is_none() || self.current().entry(&path).is_none() {
            if let Some(response) = self.api(ctx, &path).await {
                return response.into();
            }
            if let Some(reply) = self.route_handler(ctx, &path).await {
                return reply;
            }
            if matches!(*ctx.method(), Method::GET | Method::HEAD) {
                if let Some(response) = self.current().metadata.serve(&path, ctx.uri().query(), ctx.headers()) {
                    return response.into();
                }
                if let Some(response) =
                    serve_public(&self.config.public_dir(), &path, ctx.method(), ctx.headers()).await
                {
                    return response.into();
                }
                if let Some(response) = self.seo(ctx, &path).await {
                    return response.into();
                }
            }
        }
        let mut reply = self.page(ctx, &path).await;
        if detects {
            vary_on_locale(&mut reply.response);
        }
        reply
    }

    /// Security headers, configured headers and on-the-fly gzip.
    pub(super) fn decorate(&self, reply: &mut Reply, request: &http::HeaderMap) {
        let response = &mut reply.response;
        let defaults = [
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            (header::REFERRER_POLICY, "strict-origin-when-cross-origin"),
            (header::X_FRAME_OPTIONS, "SAMEORIGIN"),
        ];
        for (name, value) in defaults {
            response.headers.entry(name).or_insert(HeaderValue::from_static(value));
        }
        for (name, value) in &self.config.headers {
            response.set_header(name, value);
        }
        // A byte range counts bytes of the file as stored, so it is never encoded, though the whole file may be.
        let ranged = response.headers.contains_key(header::CONTENT_RANGE);
        if !self.config.server.compress
            || response.headers.contains_key(header::CONTENT_ENCODING)
            || (!ranged && reply.stream.is_none() && response.body.len() < 1024)
            // A handler stream, server-sent events say, must reach the client chunk by chunk.
            || matches!(reply.stream, Some(Either::Right(_)))
        {
            return;
        }
        let content_type = response.headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default();
        if !compressible(content_type) || !crate::assets::accepts(request).1 {
            return;
        }
        if ranged {
            // The identity range still carries the `Vary` of the gzipped whole file, as RFC 9110 asks of a 206.
            response.headers.append(header::VARY, HeaderValue::from_static("Accept-Encoding"));
            return;
        }
        // The gzipped bytes differ from the stored ones, which a strong ETag would vouch for.
        if let Some(etag) = response.headers.get(header::ETAG).filter(|v| !v.as_bytes().starts_with(b"W/"))
            && let Ok(weak) = HeaderValue::from_bytes(&[b"W/", etag.as_bytes()].concat())
        {
            response.headers.insert(header::ETAG, weak);
        }
        // Ranges would count bytes of the gzipped body, which differs from one compression to the next.
        response.headers.remove(header::ACCEPT_RANGES);
        if let Some(Either::Left(stream)) = reply.stream.as_mut() {
            stream.gzip();
            response.headers.insert(header::CONTENT_ENCODING, HeaderValue::from_static("gzip"));
            response.headers.append(header::VARY, HeaderValue::from_static("Accept-Encoding"));
            return;
        }
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        if encoder.write_all(&response.body).is_ok()
            && let Ok(compressed) = encoder.finish()
        {
            response.body = compressed.into();
            response.headers.insert(header::CONTENT_ENCODING, HeaderValue::from_static("gzip"));
            response.headers.append(header::VARY, HeaderValue::from_static("Accept-Encoding"));
        }
    }
}

pub(super) fn finish(reply: Reply) -> HyperResponse {
    let Reply { response, stream } = reply;
    let body = match stream {
        Some(stream) => Either::Right(Either::Right(stream)),
        None => Either::Left(Full::new(response.body)),
    };
    let mut out = hyper::Response::new(body);
    *out.status_mut() = response.status;
    *out.headers_mut() = response.headers;
    out
}

pub(super) fn sse(stream: EventStream) -> HyperResponse {
    let mut out = hyper::Response::new(Either::Right(Either::Left(stream)));
    let headers = out.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/event-stream"));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    out
}

pub(crate) async fn serve(
    server: Arc<Server>,
    listener: tokio::net::TcpListener,
    tasks: Arc<crate::tasks::Tasks>,
) -> std::io::Result<()> {
    use hyper_util::rt::{TokioExecutor, TokioIo};
    use hyper_util::server::conn::auto::Builder;
    use hyper_util::server::graceful::GracefulShutdown;

    let builder = Builder::new(TokioExecutor::new());
    let graceful = GracefulShutdown::new();
    let shutdown = shutdown_signal();
    tokio::pin!(shutdown);
    loop {
        tokio::select! {
            accepted = listener.accept() => {
                let Ok((stream, remote)) = accepted else { continue };
                let _ = stream.set_nodelay(true);
                let server = server.clone();
                let service = hyper::service::service_fn(move |request| {
                    let server = server.clone();
                    async move { Ok::<_, Infallible>(server.handle(request, remote).await) }
                });
                let connection = builder.serve_connection_with_upgrades(TokioIo::new(stream), service).into_owned();
                let connection = graceful.watch(connection);
                tokio::spawn(async move {
                    let _ = connection.await;
                });
            }
            _ = &mut shutdown => break,
        }
    }
    // Background tasks hear the stop now and finish alongside the open connections.
    tasks.stop();
    let drained = async { tokio::join!(graceful.shutdown(), tasks.drained()) };
    if tokio::time::timeout(crate::tasks::DRAIN_TIMEOUT, drained).await.is_err() {
        log::warn("shutdown timed out waiting for open requests or background tasks");
    }
    Ok(())
}

pub(super) async fn shutdown_signal() {
    let ctrl_c = tokio::signal::ctrl_c();
    #[cfg(unix)]
    {
        let mut term = match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(term) => term,
            Err(_) => return std::future::pending().await,
        };
        tokio::select! {
            _ = ctrl_c => {}
            _ = term.recv() => {}
        }
    }
    #[cfg(not(unix))]
    {
        let _ = ctrl_c.await;
    }
}
