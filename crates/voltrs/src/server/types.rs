use super::*;

/// Answer of the render methods; a streamed shell reports the same fields without `html`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Rendered {
    #[serde(default)]
    pub(super) html: String,
    pub(super) status: u16,
    pub(super) redirect: Option<RenderedRedirect>,
    /// Set when rendering fell back to another route, such as not-found.
    #[serde(default)]
    pub(super) route: Option<String>,
    /// Pages Router props that replace the loader data in the serialized state.
    #[serde(default)]
    pub(super) data: Option<Value>,
    /// The render ran out of time and left its pending Suspense boundaries to the browser.
    #[serde(default)]
    pub(super) incomplete: bool,
    /// HTML returned by `useServerInsertedHTML` callbacks, for the head.
    #[serde(default)]
    pub(super) head: String,
    #[serde(default)]
    pub(super) not_found: Option<usize>,
    #[serde(default)]
    pub(super) access: Option<crate::document::AccessFallback>,
    #[serde(default)]
    pub(super) global_error: bool,
    #[serde(flatten)]
    pub(super) hints: CacheHints,
}

/// React's output for [`Server::assemble`]: buffered, or the events that follow a streamed shell.
pub(super) enum Output {
    Buffered(Vec<u8>),
    Streamed(tokio::sync::mpsc::UnboundedReceiver<StreamEvent>),
}

#[derive(Deserialize)]
pub(super) struct RenderedRedirect {
    pub(super) location: String,
    pub(super) status: u16,
}

/// Caching hints from `getStaticProps`.
#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub(super) struct CacheHints {
    #[serde(default)]
    pub(super) revalidate: Option<u64>,
    #[serde(default, rename = "static")]
    pub(super) is_static: bool,
    /// The render read the request (`headers()`, `cookies()`, `connection()`): it is neither cached nor
    /// prerendered.
    #[serde(default)]
    pub(super) dynamic: bool,
}

/// Answer of `__VOLT__.props` for a Pages Router data request.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PropsResult {
    #[serde(default)]
    pub(super) data: Option<Value>,
    #[serde(default)]
    pub(super) not_found: bool,
    #[serde(default)]
    pub(super) redirect: Option<RenderedRedirect>,
    /// The Flight payload of an App Router page, with `[build] rsc = true`.
    #[serde(default)]
    pub(super) flight: Option<String>,
}

/// Answer of `__VOLT__.metadataRoute`: the default export and the module's segment config.
#[derive(Deserialize)]
pub(super) struct MetadataOutput {
    pub(super) value: Value,
    /// Ids returned by `generateSitemaps`, when `app/sitemap.ts` splits the sitemap.
    #[serde(default)]
    pub(super) ids: Option<Vec<String>>,
    #[serde(default)]
    pub(super) revalidate: Option<u64>,
    #[serde(default)]
    pub(super) dynamic: bool,
}

/// A rendered page with the caching hints and props its data functions returned.
pub(super) struct Page {
    pub(super) response: Response,
    pub(super) hints: CacheHints,
    pub(super) data: Option<Value>,
    /// Rendered after a timeout with boundaries left to the browser: served, but never cached.
    pub(super) incomplete: bool,
    /// The body when the page streams; `response.body` is empty then.
    pub(super) stream: Option<PageStream>,
}

/// A response on its way out, with the streaming body of a page or a route handler when there is one.
pub(super) struct Reply {
    pub(super) response: Response,
    pub(super) stream: Option<Either<PageStream, ScriptStream>>,
}

impl From<Response> for Reply {
    fn from(response: Response) -> Self {
        Self { response, stream: None }
    }
}

impl From<Page> for Reply {
    fn from(page: Page) -> Self {
        Self { response: page.response, stream: page.stream.map(Either::Left) }
    }
}

/// How React renders a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RenderMode {
    /// `renderToString`, with `[server] streaming = false`.
    String,
    /// `renderToReadableStream` buffered until every Suspense boundary is ready: cached and prerendered
    /// pages, crawlers.
    Complete,
    /// `renderToReadableStream` sent as it is produced.
    Stream,
}

impl RenderMode {
    pub(super) fn method(self) -> &'static str {
        match self {
            Self::String => "render",
            Self::Complete => "document",
            Self::Stream => "stream",
        }
    }
}

/// What `middleware.ts` leaves of a request that goes on.
pub(super) enum Edge {
    /// Continue with the request headers it replaced (`ctx`) and the app path and query it rewrote to (`target`).
    Continue {
        ctx: Option<Ctx>,
        target: Option<String>,
    },
    Respond(Response),
}

/// How a page is requested: a document load, or a client navigation from the route the client shows.
#[derive(Clone, Copy)]
pub(super) enum Navigation<'a> {
    Hard,
    Soft { from: Option<&'a str> },
}

/// Outcome of matching a path and running its loader.
pub(super) enum Resolved {
    Page(Box<PageState>),
    /// Status and app path of a redirect raised by a loader.
    Redirect(StatusCode, String),
}

impl Page {
    pub(super) fn cached(&self, ctx: &Ctx) -> CachedPage {
        CachedPage { response: self.response.clone(), data: self.data.clone(), tags: ctx.cache_tags() }
    }
}

impl From<Response> for Page {
    fn from(response: Response) -> Self {
        Self { response, hints: CacheHints::default(), data: None, incomplete: false, stream: None }
    }
}

impl From<CachedPage> for Page {
    fn from(page: CachedPage) -> Self {
        Self { response: page.response, hints: CacheHints::default(), data: page.data, incomplete: false, stream: None }
    }
}
