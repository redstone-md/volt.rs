//! Static file serving: hashed build assets from memory, `public/` from disk.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

use bytes::Bytes;
use http::{HeaderMap, HeaderValue, Method, StatusCode, header};

use crate::response::Response;

pub fn mime(path: &Path) -> &'static str {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase();
    match ext.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "map" => "application/json",
        "webmanifest" => "application/manifest+json",
        "txt" => "text/plain; charset=utf-8",
        "xml" => "application/xml",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "wasm" => "application/wasm",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

pub fn compressible(content_type: &str) -> bool {
    content_type.starts_with("text/")
        || content_type.starts_with("application/json")
        || content_type.starts_with("application/xml")
        || content_type.starts_with("application/manifest")
        || content_type.starts_with("image/svg")
        || content_type.starts_with("application/wasm")
}

/// Joins a URL path onto `root`, rejecting traversal.
pub fn safe_join(root: &Path, url_path: &str) -> Option<PathBuf> {
    let decoded = percent_encoding::percent_decode_str(url_path).decode_utf8().ok()?;
    let relative = Path::new(decoded.trim_start_matches('/'));
    if relative.components().any(|c| !matches!(c, Component::Normal(_))) {
        return None;
    }
    Some(root.join(relative))
}

/// Returns whether the client accepts `(brotli, gzip)`.
pub fn accepts(headers: &HeaderMap) -> (bool, bool) {
    let accept = headers.get(header::ACCEPT_ENCODING).and_then(|v| v.to_str().ok()).unwrap_or_default();
    (accept.contains("br"), accept.contains("gzip"))
}

struct Asset {
    body: Bytes,
    /// Content hash, for revalidated development assets.
    etag: Option<HeaderValue>,
    gzip: Option<Bytes>,
    brotli: Option<Bytes>,
    content_type: &'static str,
}

/// Immutable build assets kept in memory with their precompressed variants.
#[derive(Default)]
pub struct StaticAssets {
    files: HashMap<String, Asset>,
    /// Development builds keep their file names across rebuilds, so browsers must revalidate them.
    revalidate: bool,
}

impl StaticAssets {
    pub fn load(dir: &Path, dev: bool) -> Self {
        let mut assets = Self { revalidate: dev, ..Self::default() };
        assets.collect(dir, dir);
        assets
    }

    fn collect(&mut self, root: &Path, dir: &Path) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                self.collect(root, &path);
                continue;
            }
            let ext = path.extension().and_then(|e| e.to_str());
            if matches!(ext, Some("gz" | "br")) {
                continue;
            }
            let Ok(body) = std::fs::read(&path) else {
                continue;
            };
            let sibling = |suffix: &str| {
                let mut name = path.clone().into_os_string();
                name.push(suffix);
                std::fs::read(PathBuf::from(name)).ok().map(Bytes::from)
            };
            let key = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
            let etag = self.revalidate.then(|| {
                let mut hasher = DefaultHasher::new();
                body.hash(&mut hasher);
                HeaderValue::from_str(&format!("W/\"{:016x}\"", hasher.finish())).ok()
            });
            self.files.insert(
                key,
                Asset {
                    gzip: sibling(".gz"),
                    brotli: sibling(".br"),
                    content_type: mime(&path),
                    etag: etag.flatten(),
                    body: body.into(),
                },
            );
        }
    }

    pub fn serve(&self, key: &str, headers: &HeaderMap) -> Option<Response> {
        let asset = self.files.get(key)?;
        if let Some(etag) = &asset.etag
            && headers.get(header::IF_NONE_MATCH) == Some(etag)
        {
            return Some(
                Response::empty(StatusCode::NOT_MODIFIED)
                    .header(header::ETAG, etag.clone())
                    .header(header::CACHE_CONTROL, HeaderValue::from_static("no-cache")),
            );
        }
        let (br, gzip) = accepts(headers);
        let (body, encoding) = match (&asset.brotli, &asset.gzip) {
            (Some(body), _) if br => (body.clone(), Some("br")),
            (_, Some(body)) if gzip => (body.clone(), Some("gzip")),
            _ => (asset.body.clone(), None),
        };
        let mut response = Response::with_type(StatusCode::OK, asset.content_type, body)
            .header(
                header::CACHE_CONTROL,
                HeaderValue::from_static(if self.revalidate {
                    "no-cache"
                } else {
                    "public, max-age=31536000, immutable"
                }),
            )
            .header(header::VARY, HeaderValue::from_static("Accept-Encoding"));
        if let Some(encoding) = encoding {
            response.headers.insert(header::CONTENT_ENCODING, HeaderValue::from_static(encoding));
        }
        if let Some(etag) = &asset.etag {
            response.headers.insert(header::ETAG, etag.clone());
        }
        Some(response)
    }
}

/// The part of a file a `Range` header asks for.
#[derive(Debug, PartialEq, Eq)]
enum ByteRange {
    /// No range, or one the server may ignore: a malformed or multi-part one.
    Whole,
    /// The bytes `start..end`.
    Part(Range<u64>),
    /// A range that starts past the end of the file.
    Unsatisfiable,
}

impl ByteRange {
    /// Reads a single `bytes=a-b`, `bytes=a-` or `bytes=-n` range of a file of `len` bytes.
    fn parse(header: Option<&HeaderValue>, len: u64) -> Self {
        let Some(spec) = header.and_then(|v| v.to_str().ok()).and_then(|v| v.trim().strip_prefix("bytes=")) else {
            return Self::Whole;
        };
        let Some((first, last)) = spec.trim().split_once('-') else {
            return Self::Whole;
        };
        // Digits only: `u64::from_str` would also take `+5`, which the range grammar does not.
        let number =
            |s: &str| Some(s.trim()).filter(|s| s.bytes().all(|b| b.is_ascii_digit())).and_then(|s| s.parse().ok());
        let range = match (first.trim().is_empty(), number(first), number(last)) {
            (true, _, Some(0)) => return Self::Unsatisfiable,
            (true, _, Some(suffix)) => len.saturating_sub(suffix)..len,
            (false, Some(start), None) if last.trim().is_empty() => start..len,
            (false, Some(start), Some(end)) if start <= end => start..len.min(end.saturating_add(1)),
            _ => return Self::Whole,
        };
        if range.start >= len { Self::Unsatisfiable } else { Self::Part(range) }
    }
}

/// Reads `range` of an open file without loading the rest of it.
async fn read_range(file: &mut tokio::fs::File, range: Range<u64>) -> std::io::Result<Vec<u8>> {
    use tokio::io::{AsyncReadExt, AsyncSeekExt};
    file.seek(std::io::SeekFrom::Start(range.start)).await?;
    let mut body = vec![0; usize::try_from(range.end - range.start).map_err(std::io::Error::other)?];
    file.read_exact(&mut body).await?;
    Ok(body)
}

/// Whether an `If-None-Match` list names `etag`, ignoring weakness as RFC 9110 asks.
fn matches_weakly(header: &HeaderValue, etag: &str) -> bool {
    let Ok(list) = header.to_str() else { return false };
    list.split(',').map(str::trim).any(|tag| tag == "*" || tag.trim_start_matches("W/") == etag)
}

/// Serves a file from `public/` with ETag revalidation and single byte ranges, so media can be seeked.
pub async fn serve_public(root: &Path, url_path: &str, method: &Method, headers: &HeaderMap) -> Option<Response> {
    let path = safe_join(root, url_path)?;
    // The length, the ETag and the bytes come from one handle, so a file replaced meanwhile cannot mix versions.
    let mut file = tokio::fs::File::open(&path).await.ok()?;
    let metadata = file.metadata().await.ok()?;
    if !metadata.is_file() {
        return None;
    }
    let len = metadata.len();
    let modified = metadata.modified().ok().and_then(|m| m.duration_since(UNIX_EPOCH).ok()).unwrap_or_default();
    // Strong, so `If-Range` can use it; `decorate` weakens it on a response it compresses.
    let etag = format!("\"{:x}-{:x}\"", len, modified.as_secs());
    let cache = HeaderValue::from_static("public, max-age=0, must-revalidate");
    let tag = HeaderValue::from_str(&etag).ok()?;
    if headers.get(header::IF_NONE_MATCH).is_some_and(|v| matches_weakly(v, &etag)) {
        return Some(
            Response::empty(StatusCode::NOT_MODIFIED).header(header::ETAG, tag).header(header::CACHE_CONTROL, cache),
        );
    }
    // A range resumes a copy the client already has, so it is sent only while that copy is current. A date in
    // `If-Range` cannot be checked without `Last-Modified`, so it gets the whole file too. Ranges are defined for
    // GET alone, so HEAD describes the whole file.
    let range = match headers.get(header::IF_RANGE) {
        _ if method != Method::GET => ByteRange::Whole,
        Some(validator) if validator.as_bytes() != etag.as_bytes() => ByteRange::Whole,
        _ => ByteRange::parse(headers.get(header::RANGE), len),
    };
    let (status, body, content_range) = match range {
        ByteRange::Whole => (StatusCode::OK, read_range(&mut file, 0..len).await.ok()?, None),
        ByteRange::Part(range) => {
            let content_range = format!("bytes {}-{}/{len}", range.start, range.end - 1);
            (StatusCode::PARTIAL_CONTENT, read_range(&mut file, range).await.ok()?, Some(content_range))
        }
        ByteRange::Unsatisfiable => (StatusCode::RANGE_NOT_SATISFIABLE, Vec::new(), Some(format!("bytes */{len}"))),
    };
    let mut response = Response::with_type(status, mime(&path), body)
        .header(header::ETAG, tag)
        .header(header::CACHE_CONTROL, cache)
        .header(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    if let Some(value) = content_range.and_then(|v| HeaderValue::from_str(&v).ok()) {
        response.headers.insert(header::CONTENT_RANGE, value);
    }
    Some(response)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revalidates_development_assets() {
        let dir = std::env::temp_dir().join(format!("volt-assets-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("js")).unwrap();
        std::fs::write(dir.join("js/main.js"), "export {};").unwrap();
        let none = HeaderMap::new();
        let production = StaticAssets::load(&dir, false).serve("js/main.js", &none).unwrap();
        assert!(production.headers.get(header::ETAG).is_none());

        let assets = StaticAssets::load(&dir, true);
        let first = assets.serve("js/main.js", &none).unwrap();
        assert_eq!(first.status, StatusCode::OK);
        assert_eq!(first.headers[header::CACHE_CONTROL], "no-cache");
        let mut headers = HeaderMap::new();
        headers.insert(header::IF_NONE_MATCH, first.headers[header::ETAG].clone());
        assert_eq!(assets.serve("js/main.js", &headers).unwrap().status, StatusCode::NOT_MODIFIED);
        headers.insert(header::IF_NONE_MATCH, HeaderValue::from_static("\"other\""));
        assert_eq!(assets.serve("js/main.js", &headers).unwrap().status, StatusCode::OK);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn parses_byte_ranges() {
        let parse = |value: &str| ByteRange::parse(Some(&HeaderValue::from_str(value).unwrap()), 100);
        assert_eq!(ByteRange::parse(None, 100), ByteRange::Whole);
        assert_eq!(parse("bytes=10-19"), ByteRange::Part(10..20));
        assert_eq!(parse("bytes=10-"), ByteRange::Part(10..100));
        assert_eq!(parse("bytes=-30"), ByteRange::Part(70..100));
        assert_eq!(parse("bytes=-300"), ByteRange::Part(0..100));
        assert_eq!(parse("bytes=90-500"), ByteRange::Part(90..100));
        assert_eq!(parse("bytes=100-"), ByteRange::Unsatisfiable);
        assert_eq!(parse("bytes=-0"), ByteRange::Unsatisfiable);
        assert_eq!(parse("bytes=20-10"), ByteRange::Whole);
        assert_eq!(parse("bytes=0-1,5-6"), ByteRange::Whole);
        assert_eq!(parse("items=0-1"), ByteRange::Whole);
        assert_eq!(parse("bytes=+1-+2"), ByteRange::Whole);
        assert_eq!(parse("bytes=-+5"), ByteRange::Whole);
        assert_eq!(ByteRange::parse(Some(&HeaderValue::from_static("bytes=0-")), 0), ByteRange::Unsatisfiable);
    }

    #[tokio::test]
    async fn serves_public_ranges() {
        let dir = std::env::temp_dir().join(format!("volt-public-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("clip.mp4"), (0..=255u8).collect::<Vec<_>>()).unwrap();
        let request = |range: Option<&'static str>, if_range: Option<HeaderValue>| {
            let mut headers = HeaderMap::new();
            if let Some(range) = range {
                headers.insert(header::RANGE, HeaderValue::from_static(range));
            }
            if let Some(validator) = if_range {
                headers.insert(header::IF_RANGE, validator);
            }
            headers
        };

        let serve = async |method: Method, headers: HeaderMap| {
            serve_public(&dir, "/clip.mp4", &method, &headers).await.unwrap()
        };

        let whole = serve(Method::GET, request(None, None)).await;
        assert_eq!(whole.status, StatusCode::OK);
        assert_eq!(whole.headers[header::ACCEPT_RANGES], "bytes");
        assert_eq!(whole.body.len(), 256);

        let part = serve(Method::GET, request(Some("bytes=16-31"), None)).await;
        assert_eq!(part.status, StatusCode::PARTIAL_CONTENT);
        assert_eq!(part.headers[header::CONTENT_RANGE], "bytes 16-31/256");
        assert_eq!(part.body.as_ref(), (16..32u8).collect::<Vec<_>>());

        let outside = serve(Method::GET, request(Some("bytes=256-"), None)).await;
        assert_eq!(outside.status, StatusCode::RANGE_NOT_SATISFIABLE);
        assert_eq!(outside.headers[header::CONTENT_RANGE], "bytes */256");

        let head = serve(Method::HEAD, request(Some("bytes=256-"), None)).await;
        assert_eq!(head.status, StatusCode::OK);
        assert!(head.headers.get(header::CONTENT_RANGE).is_none());

        let etag = whole.headers[header::ETAG].clone();
        let resumed = serve(Method::GET, request(Some("bytes=16-31"), Some(etag.clone()))).await;
        assert_eq!(resumed.status, StatusCode::PARTIAL_CONTENT);
        let restarted =
            serve(Method::GET, request(Some("bytes=16-31"), Some(HeaderValue::from_static("\"old\"")))).await;
        assert_eq!(restarted.status, StatusCode::OK);
        assert_eq!(restarted.body.len(), 256);

        // A copy gzipped on the fly carries the weak form of the ETag.
        let mut revalidate = HeaderMap::new();
        let list = format!("\"other\", W/{}", etag.to_str().unwrap());
        revalidate.insert(header::IF_NONE_MATCH, HeaderValue::from_str(&list).unwrap());
        assert_eq!(serve(Method::GET, revalidate).await.status, StatusCode::NOT_MODIFIED);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn rejects_traversal() {
        let root = Path::new("/srv/public");
        assert!(safe_join(root, "/../etc/passwd").is_none());
        assert!(safe_join(root, "/%2e%2e/etc/passwd").is_none());
        assert_eq!(safe_join(root, "/img/a.png").unwrap(), PathBuf::from("/srv/public/img/a.png"));
    }
}
