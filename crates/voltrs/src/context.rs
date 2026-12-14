use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::str::FromStr;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use bytes::Bytes;
use http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri, header};
use serde::de::DeserializeOwned;

use crate::cache::{PageCache, Target};
use crate::config::Config;
use crate::error::{Error, Result};
use crate::form::FormData;
use crate::response::{Cookie, Response};
use crate::router::Params;

/// Application state registered with [`crate::App::state`].
#[derive(Default)]
pub struct State {
    values: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

impl State {
    /// Registers a value; [`crate::App::state`] does this for the running server.
    pub fn insert<T: Send + Sync + 'static>(&mut self, value: T) {
        self.values.insert(TypeId::of::<T>(), Box::new(value));
    }

    pub fn get<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.values.get(&TypeId::of::<T>()).and_then(|v| v.downcast_ref())
    }
}

pub(crate) struct RequestParts {
    pub method: Method,
    pub uri: Uri,
    pub headers: HeaderMap,
    pub body: Bytes,
    pub remote: Option<SocketAddr>,
    pub started: Instant,
}

/// Response hint listing revalidated paths; the client runtime drops matching cached route data.
pub const REVALIDATE_HEADER: &str = "x-volt-revalidate";

/// Revalidates every path.
const REVALIDATE_ALL: &str = "*";

/// Path characters escaped in the revalidate header: controls, non-ASCII (implicitly) and the list separator.
const HEADER_UNSAFE: &percent_encoding::AsciiSet = &percent_encoding::CONTROLS.add(b',').add(b'%').add(b' ');

#[derive(Default)]
pub(crate) struct ResponseParts {
    pub headers: Vec<(HeaderName, HeaderValue)>,
    pub status: Option<StatusCode>,
    pub revalidate: Vec<String>,
    /// Tells only the client to drop its route data; the shared server cache is left alone.
    pub refresh_client: bool,
    /// Cache tags of the page being rendered, see [`Ctx::cache_tag`].
    pub tags: Vec<String>,
}

impl ResponseParts {
    pub fn apply(self, response: &mut Response) {
        if let Some(status) = self.status {
            response.status = status;
        }
        for (name, value) in self.headers {
            response.headers.append(name, value);
        }
        let client_all = self.refresh_client.then_some(REVALIDATE_ALL);
        let list: Vec<String> = client_all
            .into_iter()
            .chain(self.revalidate.iter().map(String::as_str).filter(|path| client_all != Some(*path)))
            .map(|path| percent_encoding::utf8_percent_encode(path, HEADER_UNSAFE).to_string())
            .collect();
        if list.is_empty() {
            return;
        }
        if let Ok(value) = HeaderValue::from_str(&list.join(",")) {
            response.headers.insert(HeaderName::from_static(REVALIDATE_HEADER), value);
        }
    }
}

/// Per-request context passed to actions, loaders, API handlers and middleware.
#[derive(Clone)]
pub struct Ctx {
    request: Arc<RequestParts>,
    params: Arc<Params>,
    locale: Option<Arc<str>>,
    state: Arc<State>,
    config: Arc<Config>,
    cache: Arc<PageCache>,
    response: Arc<Mutex<ResponseParts>>,
    extensions: Arc<Mutex<HashMap<TypeId, Box<dyn Any + Send + Sync>>>>,
}

impl Ctx {
    pub(crate) fn new(request: RequestParts, state: Arc<State>, config: Arc<Config>, cache: Arc<PageCache>) -> Self {
        Self {
            request: Arc::new(request),
            params: Arc::default(),
            locale: None,
            state,
            config,
            cache,
            response: Arc::default(),
            extensions: Arc::default(),
        }
    }

    /// A context for one request outside the server, to call actions, loaders and guards from tests.
    /// It uses the default configuration and the given state.
    pub fn from_request(request: http::Request<Bytes>, state: State) -> Self {
        let (parts, body) = request.into_parts();
        let request = RequestParts {
            method: parts.method,
            uri: parts.uri,
            headers: parts.headers,
            body,
            remote: None,
            started: Instant::now(),
        };
        let config = Config::default();
        let cache = PageCache::shared(0, config.i18n.clone());
        Self::new(request, Arc::new(state), Arc::new(config), cache)
    }

    /// Response headers (cookies included) and status set so far, for tests.
    pub fn response_headers(&self) -> Vec<(String, String)> {
        self.lock_response()
            .headers
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_str().unwrap_or_default().to_owned()))
            .collect()
    }

    pub(crate) fn with_params(&self, params: Params) -> Self {
        Self { params: Arc::new(params), ..self.clone() }
    }

    /// The same request at another URI or with other headers, as middleware rewrites it; the response
    /// headers set so far stay shared.
    pub(crate) fn with_request(&self, uri: Option<Uri>, headers: Option<HeaderMap>) -> Self {
        let request = &self.request;
        let parts = RequestParts {
            method: request.method.clone(),
            uri: uri.unwrap_or_else(|| request.uri.clone()),
            headers: headers.unwrap_or_else(|| request.headers.clone()),
            body: request.body.clone(),
            remote: request.remote,
            started: request.started,
        };
        Self { request: Arc::new(parts), ..self.clone() }
    }

    pub(crate) fn with_locale(&self, locale: &str) -> Self {
        Self { locale: Some(Arc::from(locale)), ..self.clone() }
    }

    pub(crate) fn take_response(&self) -> ResponseParts {
        std::mem::take(&mut *self.lock_response())
    }

    fn lock_response(&self) -> MutexGuard<'_, ResponseParts> {
        self.response.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn method(&self) -> &Method {
        &self.request.method
    }

    pub fn uri(&self) -> &Uri {
        &self.request.uri
    }

    pub fn path(&self) -> &str {
        self.request.uri.path()
    }

    pub fn query_string(&self) -> &str {
        self.request.uri.query().unwrap_or_default()
    }

    /// Deserializes the query string with the same lenient rules as forms.
    pub fn query<T: DeserializeOwned>(&self) -> Result<T> {
        crate::form::from_bytes(self.query_string().as_bytes()).map_err(|e| Error::bad_request(e.to_string()))
    }

    pub fn query_param(&self, name: &str) -> Option<String> {
        crate::form::parse_pairs(self.query_string().as_bytes())
            .into_iter()
            .find(|(key, _)| key == name)
            .and_then(|(_, values)| values.into_iter().next())
    }

    pub fn params(&self) -> &Params {
        &self.params
    }

    pub fn param(&self, name: &str) -> Option<&str> {
        self.params.get(name)
    }

    /// Parses a route param, answering 404 when it is missing or malformed.
    pub fn param_as<T: FromStr>(&self, name: &str) -> Result<T> {
        self.param(name).and_then(|v| v.parse().ok()).ok_or_else(Error::not_found)
    }

    /// Active locale of the request: the `[i18n]` locale of the page URL (for actions, of the page
    /// that called them), else the default locale, else `[site] language`.
    pub fn locale(&self) -> &str {
        self.locale.as_deref().unwrap_or_else(|| self.config.default_locale())
    }

    /// Locales configured in `[i18n]`; empty when internationalized routing is off.
    pub fn locales(&self) -> &[String] {
        &self.config.i18n.locales
    }

    pub fn headers(&self) -> &HeaderMap {
        &self.request.headers
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.request.headers.get(name).and_then(|v| v.to_str().ok())
    }

    pub fn cookie(&self, name: &str) -> Option<String> {
        self.request
            .headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|v| v.split(';'))
            .filter_map(|pair| pair.trim().split_once('='))
            .find(|(key, _)| *key == name)
            .map(|(_, value)| percent_encoding::percent_decode_str(value).decode_utf8_lossy().into_owned())
    }

    pub fn body(&self) -> &Bytes {
        &self.request.body
    }

    pub fn json<T: DeserializeOwned>(&self) -> Result<T> {
        serde_json::from_slice(&self.request.body).map_err(|e| Error::bad_request(format!("invalid JSON body: {e}")))
    }

    /// Deserializes a multipart body (files included) or, for any other content type, an urlencoded
    /// body with the lenient form rules.
    pub fn form<T: DeserializeOwned>(&self) -> Result<T> {
        let content_type = self.header("content-type").unwrap_or_default();
        let form = match FormData::from_request(content_type, &self.request.body) {
            Ok(Some(form)) => form,
            Ok(None) => FormData::urlencoded(&self.request.body),
            Err(error) => return Err(Error::bad_request(error.to_string())),
        };
        form.decode().map_err(|e| Error::bad_request(e.to_string()))
    }

    /// Parses a `multipart/form-data` (or urlencoded) body into text fields and files.
    pub fn multipart(&self) -> Result<FormData> {
        let content_type = self.header("content-type").unwrap_or_default();
        match FormData::from_request(content_type, &self.request.body) {
            Ok(Some(form)) => Ok(form),
            Ok(None) => Err(Error::new(StatusCode::UNSUPPORTED_MEDIA_TYPE, "expected a form body")),
            Err(error) => Err(Error::bad_request(error.to_string())),
        }
    }

    /// Time since the request arrived.
    pub fn elapsed(&self) -> Duration {
        self.request.started.elapsed()
    }

    pub fn remote_addr(&self) -> Option<SocketAddr> {
        self.request.remote
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Returns state registered with [`crate::App::state`]. Panics if it was not registered.
    pub fn state<T: Send + Sync + 'static>(&self) -> &T {
        self.try_state().unwrap_or_else(|| panic!("state `{}` is not registered", std::any::type_name::<T>()))
    }

    pub fn try_state<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.state.get()
    }

    /// Runs a future in the background, past the response. In the server, shutdown waits for it (up to
    /// 10 seconds), so work such as sending an e-mail is not cut off by a deploy. Await the handle to
    /// wait for its result, or drop it to let the work finish on its own.
    pub fn spawn<F>(&self, future: F) -> tokio::task::JoinHandle<F::Output>
    where
        F: std::future::Future + Send + 'static,
        F::Output: Send + 'static,
    {
        match self.try_state::<Arc<crate::tasks::Tasks>>() {
            Some(tasks) => tasks.spawn(future),
            None => tokio::spawn(future),
        }
    }

    /// Attaches a value to this request, for a guard or middleware to hand what it found (the signed-in
    /// user, say) to the handler. One value per type; a second insert replaces the first.
    pub fn insert_extension<T: Clone + Send + Sync + 'static>(&self, value: T) {
        self.lock_extensions().insert(TypeId::of::<T>(), Box::new(value));
    }

    /// A value attached with [`Ctx::insert_extension`] earlier in this request.
    pub fn extension<T: Clone + Send + Sync + 'static>(&self) -> Option<T> {
        self.lock_extensions().get(&TypeId::of::<T>()).and_then(|v| v.downcast_ref::<T>()).cloned()
    }

    /// Like [`Ctx::extension`], but a missing value is an internal error: the guard that provides it
    /// did not run, which is a bug in the app rather than a bad request.
    pub fn require_extension<T: Clone + Send + Sync + 'static>(&self) -> Result<T> {
        self.extension()
            .ok_or_else(|| Error::internal(format!("request extension `{}` is missing", std::any::type_name::<T>())))
    }

    fn lock_extensions(&self) -> MutexGuard<'_, HashMap<TypeId, Box<dyn Any + Send + Sync>>> {
        self.extensions.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn set_cookie(&self, cookie: Cookie) {
        if let Ok(value) = HeaderValue::from_str(&cookie.to_header()) {
            self.lock_response().headers.push((header::SET_COOKIE, value));
        }
    }

    /// Sets a cookie whose value the client can read but not change: an HMAC-SHA256 signature over the
    /// name, value and expiry is appended. Needs `VOLT_SECRET` or [`crate::App::secret`].
    pub fn set_signed_cookie(&self, cookie: Cookie) -> Result<()> {
        let value = crate::keys::sign(cookie.name(), cookie.value(), cookie.expires_at())?;
        self.set_cookie(cookie.with_value(value));
        Ok(())
    }

    /// The value of a cookie set with [`Ctx::set_signed_cookie`]; `None` when it is missing, altered,
    /// renamed or past its `Max-Age`.
    pub fn signed_cookie(&self, name: &str) -> Option<String> {
        crate::keys::verify(name, &self.cookie(name)?)
    }

    /// Sets a cookie the client can neither read nor change (ChaCha20-Poly1305). Needs `VOLT_SECRET`
    /// or [`crate::App::secret`].
    pub fn set_private_cookie(&self, cookie: Cookie) -> Result<()> {
        let value = crate::keys::seal(cookie.name(), cookie.value(), cookie.expires_at())?;
        self.set_cookie(cookie.with_value(value));
        Ok(())
    }

    /// The value of a cookie set with [`Ctx::set_private_cookie`]; `None` when it is missing, altered,
    /// renamed or past its `Max-Age`.
    pub fn private_cookie(&self, name: &str) -> Option<String> {
        crate::keys::open(name, &self.cookie(name)?)
    }

    pub fn remove_cookie(&self, name: &str) {
        self.set_cookie(Cookie::removal(name));
    }

    pub fn set_header(&self, name: &str, value: &str) {
        if let (Ok(name), Ok(value)) = (HeaderName::try_from(name), HeaderValue::try_from(value)) {
            self.lock_response().headers.push((name, value));
        }
    }

    pub fn set_status(&self, status: StatusCode) {
        self.lock_response().status = Some(status);
    }

    /// Drops every cached page on the server and every route's cached data on the client,
    /// and makes the client re-run the current route's loader.
    pub fn revalidate(&self) -> usize {
        self.hint(REVALIDATE_ALL.to_owned());
        Target::Prefix("/".to_owned()).apply(&self.cache)
    }

    /// Purges the cached page at `path` (or every page of a pattern like `/blog/[slug]`) on this
    /// server and tells the client runtime to drop its matching route data. See [`crate::revalidate_path`].
    pub fn revalidate_path(&self, path: &str) -> usize {
        self.hint(path.to_owned());
        Target::Path(path.to_owned()).apply(&self.cache)
    }

    /// Purges cached pages at or below `prefix` on this server and the client. See [`crate::revalidate_prefix`].
    pub fn revalidate_prefix(&self, prefix: &str) -> usize {
        self.hint(format!("{}/[[...path]]", prefix.trim_end_matches('/')));
        Target::Prefix(prefix.to_owned()).apply(&self.cache)
    }

    /// Tags the page this request renders, so [`Ctx::revalidate_tag`] or [`crate::revalidate_tag`] can purge
    /// it later. Call it from loaders that read shared data, such as a list of posts.
    pub fn cache_tag(&self, tag: &str) {
        let mut response = self.lock_response();
        if !response.tags.iter().any(|t| t == tag) {
            response.tags.push(tag.to_owned());
        }
    }

    /// Purges every cached page tagged with `tag` on this server and tells the client to refetch its route data.
    pub fn revalidate_tag(&self, tag: &str) -> usize {
        self.refresh_client();
        Target::Tag(tag.to_owned()).apply(&self.cache)
    }

    pub(crate) fn cache_tags(&self) -> Vec<String> {
        self.lock_response().tags.clone()
    }

    fn hint(&self, path: String) {
        let mut response = self.lock_response();
        if !response.revalidate.contains(&path) {
            response.revalidate.push(path);
        }
    }

    /// Asks the client to refetch every route's data without touching the server cache.
    pub(crate) fn refresh_client(&self) {
        self.lock_response().refresh_client = true;
    }

    pub(crate) fn sets_cookies(&self) -> bool {
        self.lock_response().headers.iter().any(|(name, _)| name == header::SET_COOKIE)
    }
}
