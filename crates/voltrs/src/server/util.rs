use super::*;

/// Responses of the detecting root differ by the visitor's language and locale cookie.
pub(super) fn vary_on_locale(response: &mut Response) {
    response.headers.append(header::VARY, HeaderValue::from_static("Accept-Language, Cookie"));
}

pub(super) fn not_found_text() -> Response {
    Response::text("Not Found").status(StatusCode::NOT_FOUND)
}

/// Splits `path?query` at the query; the hash is dropped.
pub(super) fn split_query(target: &str) -> (&str, Option<&str>) {
    let target = target.split('#').next().unwrap_or(target);
    match target.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (target, None),
    }
}

/// Host name of a `Host` header, without the port.
pub(super) fn hostname(host: &str) -> String {
    let name = match host.find(']') {
        Some(end) if host.starts_with('[') => &host[..=end],
        _ => host.split(':').next().unwrap_or(host),
    };
    name.to_ascii_lowercase()
}

pub(super) fn with_query(path: &str, query: Option<&str>) -> String {
    match query {
        Some(query) if !query.is_empty() => format!("{path}?{query}"),
        _ => path.to_owned(),
    }
}

pub(super) fn fill(destination: &str, params: &Params) -> String {
    if destination.starts_with("http://") || destination.starts_with("https://") {
        return destination.to_owned();
    }
    RoutePattern::parse(destination).fill(params)
}

pub(super) const PRIVATE_CACHE: &str = "private, no-cache, no-store, max-age=0, must-revalidate";

/// How a no-JavaScript form submission is answered.
pub(super) struct NativeForm {
    pub(super) back: String,
    pub(super) stateful: bool,
}

/// A form posted to a page URL by a `useActionState` permalink, recognized by React's action fields.
pub(super) fn permalink_form(ctx: &Ctx) -> Option<FormData> {
    let content_type = ctx.header("content-type").unwrap_or_default();
    FormData::from_request(content_type, ctx.body()).ok().flatten().filter(|form| form.marker().action.is_some())
}

/// Where a no-JavaScript submission returns: a local `redirect` field, else a same-origin referer, else `/`.
/// Anything that could leave the site (`//host`, `javascript:`, another origin) is ignored.
pub(super) fn return_path(ctx: &Ctx, requested: Option<&str>) -> String {
    // The referer is a public URL; the result is an app path, which redirects prefix with the base path.
    let referer = || {
        let uri: http::Uri = ctx.header("referer")?.parse().ok()?;
        let host = ctx.header("x-forwarded-host").or_else(|| ctx.header("host"))?;
        if uri.authority()?.as_str() != host {
            return None;
        }
        let path = ctx.config().app_path(uri.path())?;
        Some(match uri.query() {
            Some(query) => format!("{path}?{query}"),
            None => path.to_owned(),
        })
    };
    requested
        .filter(|path| is_local_path(path))
        .map(str::to_owned)
        .or_else(referer)
        .filter(|path| is_local_path(path))
        .unwrap_or_else(|| "/".into())
}

pub(super) fn is_local_path(path: &str) -> bool {
    path.starts_with('/') && !path.starts_with("//") && !path.starts_with("/\\") && !path.contains(char::is_control)
}

/// Rejects actions posted from another origin (CSRF).
pub(super) fn same_origin(ctx: &Ctx) -> bool {
    let Some(origin) = ctx.header("origin") else {
        return true;
    };
    let host = ctx.header("x-forwarded-host").or_else(|| ctx.header("host")).unwrap_or_default();
    let Some((scheme, rest)) = origin.split_once("://") else { return false };
    // Behind a TLS proxy, a page served over plain HTTP on the same host is another origin.
    let proto = ctx.header("x-forwarded-proto").and_then(|p| p.split(',').next()).map(str::trim);
    rest == host && proto.is_none_or(|proto| proto.eq_ignore_ascii_case(scheme))
}

/// Next.js-style search params: repeated keys become arrays.
pub(super) fn search_params(search: &str) -> Value {
    let mut map = Map::new();
    for (key, values) in crate::form::parse_pairs(search.trim_start_matches('?').as_bytes()) {
        let value = match values.len() {
            1 => Value::String(values.into_iter().next().unwrap_or_default()),
            _ => Value::Array(values.into_iter().map(Value::String).collect()),
        };
        map.insert(key, value);
    }
    Value::Object(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(headers: &[(&str, &str)]) -> Ctx {
        let mut request = http::Request::builder().method("POST").uri("/_volt/action/save");
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        Ctx::from_request(request.body(Bytes::new()).unwrap(), crate::context::State::default())
    }

    #[test]
    fn checks_the_origin_of_actions() {
        assert!(same_origin(&ctx(&[("host", "a.com")])));
        assert!(same_origin(&ctx(&[("host", "a.com"), ("origin", "https://a.com")])));
        assert!(!same_origin(&ctx(&[("host", "a.com"), ("origin", "https://b.com")])));
        assert!(!same_origin(&ctx(&[("host", "a.com"), ("origin", "null")])));
        let tls = [("host", "a.com"), ("x-forwarded-proto", "https")];
        assert!(same_origin(&ctx(&[tls[0], tls[1], ("origin", "https://a.com")])));
        assert!(!same_origin(&ctx(&[tls[0], tls[1], ("origin", "http://a.com")])));
    }
}
