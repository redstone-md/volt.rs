//! The canonical spelling of a URL path that routing, matchers and `nextUrl` share.

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};

/// Characters a canonical path segment keeps as they are: RFC 3986 `pchar` without `%`.
const PCHAR: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~')
    .remove(b'!')
    .remove(b'$')
    .remove(b'&')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')')
    .remove(b'*')
    .remove(b'+')
    .remove(b',')
    .remove(b';')
    .remove(b'=')
    .remove(b':')
    .remove(b'@');

/// One spelling of a URL path: empty and dot segments (percent-encoded ones too) resolved, no trailing slash, and
/// each segment decoded once and re-encoded, so that decoding it again as [`RoutePattern::matches`] does gives the
/// same segment. Middleware matchers, `nextUrl` and routing all read this form, which keeps `/dash%62oard` or
/// `//dashboard` from reaching `/dashboard` past a matcher written for it.
pub fn canonical_path(path: &str) -> String {
    let mut segments: Vec<String> = Vec::new();
    for raw in path.split('/') {
        let decoded = percent_decode_str(raw).decode_utf8_lossy();
        match decoded.as_ref() {
            "" | "." => {}
            ".." => {
                segments.pop();
            }
            segment => segments.push(utf8_percent_encode(segment, PCHAR).to_string()),
        }
    }
    format!("/{}", segments.join("/"))
}
