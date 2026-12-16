//! Assembles the final HTML document around React's output.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::manifest::{Manifest, RouteEntry};

mod splice;

pub use splice::Splice;

pub const NOT_FOUND_ROUTE: &str = "/_not-found";
pub const ERROR_ROUTE: &str = "/_error";

/// A route segment that renders its `forbidden` or `unauthorized` file in place of its children.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessFallback {
    /// 403 for `forbidden()`, 401 for `unauthorized()`.
    pub status: u16,
    /// Index of the segment in the route.
    pub index: usize,
}

/// Everything the client and the server renderer need to build the same React tree.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageState {
    pub route: String,
    pub pathname: String,
    pub search: String,
    pub params: Value,
    pub search_params: Value,
    pub data: Value,
    pub status: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<Value>,
    /// Result of a no-JavaScript action submission, for `useActionState` (`{ action, data | error }`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<Value>,
    /// Index of the route segment whose `not-found.tsx` replaces its children after `notFound()`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_found: Option<usize>,
    /// The segment showing its `forbidden` or `unauthorized` file after `forbidden()` or `unauthorized()`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access: Option<AccessFallback>,
    /// 401 or 403 when the page's Rust loader or guard refused it: the page renders its nearest `unauthorized`
    /// or `forbidden` file instead, as after `unauthorized()` or `forbidden()`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub denied: Option<u16>,
    /// Set when `global-error.tsx` replaced the whole document because the root layout failed.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub global_error: bool,
    pub build_id: String,
    pub site: Site,
    /// Active locale: the URL's `[i18n]` locale prefix, else the default locale, else `[site] language`.
    pub locale: String,
    /// Set by `volt export`: the client reads route data from `/_volt/data/<path>.json` files.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub export: bool,
    /// What each parallel route slot renders, keyed by slot directory (`/dashboard/@team`).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub slots: BTreeMap<String, SlotState>,
    /// With `[build] rsc = true`, the Flight payload of an App Router page for a client navigation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flight: Option<String>,
    /// Set on a client navigation that only changes slots: the client keeps its current page.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub retain: bool,
    /// Cache tags of a prerendered page, kept in its route data file so the server can purge it by tag.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// The request a server render reads with `headers()` and `cookies()`. Never serialized with the state,
    /// which is sent to the browser: the renderer receives it beside the state.
    #[serde(skip)]
    pub request: Option<Arc<RenderRequest>>,
}

/// What `next/headers` sees of the request while a page renders.
#[derive(Debug, Default, Serialize)]
pub struct RenderRequest {
    pub headers: Vec<(String, String)>,
    /// A `force-static` page: it sees no headers and reading them does not make it dynamic, as in Next.js.
    #[serde(rename = "static", skip_serializing_if = "std::ops::Not::not")]
    pub fixed: bool,
}

/// The page a slot renders. `route` is `None` when no page of the slot matches the URL: a hard load renders the
/// slot's `default`, a client navigation keeps what the slot showed before.
#[derive(Debug, Clone, Serialize)]
pub struct SlotState {
    pub route: Option<String>,
    pub params: Value,
    pub data: Value,
    /// Set when the page's loader failed: the slot renders its `not-found` or `error` file instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<Value>,
}

impl Default for SlotState {
    fn default() -> Self {
        Self { route: None, params: Value::Object(Default::default()), data: Value::Null, error: None }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Site {
    pub name: String,
    pub url: String,
}

/// JSON-safe for embedding inside `<script>`.
pub fn script_json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value)
        .unwrap_or_else(|_| "null".into())
        .replace('<', "\\u003c")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

pub fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

pub struct Document<'a> {
    pub manifest: &'a Manifest,
    pub route: Option<&'a RouteEntry>,
    pub state: &'a PageState,
    pub dev: bool,
    pub base_path: &'a str,
    /// HTML collected by `useServerInsertedHTML` during rendering.
    pub inserted: &'a str,
}

impl Document<'_> {
    /// The complete document around React's buffered output.
    pub fn render(&self, html: &[u8]) -> String {
        let mut splice = self.splice();
        let mut out = splice.push(html);
        out.extend(splice.finish());
        String::from_utf8(out).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
    }

    /// Inserts this document's head and body additions into HTML that arrives in chunks.
    pub fn splice(&self) -> Splice {
        Splice::new(self.head(), self.body()).lang(&self.state.locale)
    }

    fn head(&self) -> String {
        let client = &self.manifest.client;
        let mut head = String::new();
        for font in &client.fonts {
            head.push_str(&format!(
                "<link rel=\"preload\" href=\"{font}\" as=\"font\" type=\"{}\" crossorigin=\"\">",
                font_type(font)
            ));
        }
        for css in &client.css {
            head.push_str(&format!("<link rel=\"stylesheet\" href=\"{css}\">"));
        }
        head.push_str(self.inserted);
        let chunks = self.route.map(|r| r.chunks.as_slice()).unwrap_or_default();
        for chunk in std::iter::once(&client.entry).chain(&client.preload).chain(chunks) {
            head.push_str(&format!("<link rel=\"modulepreload\" href=\"{chunk}\">"));
        }
        head
    }

    fn body(&self) -> String {
        let mut body = format!(
            "<script id=\"__VOLT_DATA__\" type=\"application/json\">{}</script><script type=\"module\" src=\"{}\"></script>",
            script_json(self.state),
            self.manifest.client.entry
        );
        if self.dev {
            body.push_str(&crate::dev::client(self.base_path, self.manifest.revision));
        }
        body
    }
}

fn font_type(url: &str) -> &'static str {
    match url.rsplit('.').next() {
        Some("woff") => "font/woff",
        Some("ttf") => "font/ttf",
        Some("otf") => "font/otf",
        _ => "font/woff2",
    }
}

/// Development error page for render failures.
pub fn error_overlay(title: &str, detail: &str, base_path: &str) -> String {
    format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>{t}</title><style>\
body{{margin:0;font:14px/1.6 ui-monospace,monospace;background:#0b0b0f;color:#e4e4e7}}\
main{{max-width:960px;margin:0 auto;padding:48px 24px}}h1{{color:#facc15;font-size:18px}}\
pre{{white-space:pre-wrap;background:#18181b;border:1px solid #27272a;border-radius:8px;padding:16px;overflow:auto}}\
</style></head><body><main><h1>⚡ {t}</h1><pre>{d}</pre></main>{c}</body></html>",
        t = escape_html(title),
        d = escape_html(detail),
        c = crate::dev::client(base_path, 0)
    )
}

#[cfg(test)]
mod tests;
