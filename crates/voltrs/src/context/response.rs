//! The response side of [`Ctx`]: cookies, headers, status and cache revalidation.

use super::*;

/// Response hint listing revalidated paths; the client runtime drops matching cached route data.
pub const REVALIDATE_HEADER: &str = "x-volt-revalidate";

/// Revalidates every path.
pub(super) const REVALIDATE_ALL: &str = "*";

/// Path characters escaped in the revalidate header: controls, non-ASCII (implicitly) and the list separator.
pub(super) const HEADER_UNSAFE: &percent_encoding::AsciiSet = &percent_encoding::CONTROLS.add(b',').add(b'%').add(b' ');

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

impl Ctx {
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
