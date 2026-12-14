//! `[images]`: the image optimizer and the remote images it may fetch.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ImageConfig {
    /// Serve `/_volt/image` resizing for `<Image>`.
    pub optimize: bool,
    /// Concurrent resize jobs. `0` picks the CPU count.
    pub concurrency: usize,
    /// Modern output formats in order of preference, picked by the request's `Accept` header:
    /// `image/avif` and `image/webp`. Empty keeps the source format.
    pub formats: Vec<String>,
    /// Widths of `srcset` candidates for full-width layouts (`sizes` in `vw`, `fill`, no `width`).
    pub device_sizes: Vec<u32>,
    /// Widths of `srcset` candidates for fixed-size images; joined with `device_sizes`.
    pub image_sizes: Vec<u32>,
    /// Qualities `/_volt/image` accepts; `<Image quality>` is rounded to the closest. Every other value is
    /// refused, so a client cannot fill the cache or the encoders by varying `q`.
    pub qualities: Vec<u8>,
    /// Remote URLs the optimizer may fetch; anything else is refused.
    pub remote_patterns: Vec<RemotePattern>,
    /// Seconds a fetched remote original is reused before it is downloaded again, and the `max-age` of
    /// optimized remote images.
    pub minimum_cache_ttl: u64,
    /// Serves SVG sources through the optimizer (unchanged, under `content_security_policy`).
    pub dangerously_allow_svg: bool,
    /// Lets remote hosts resolve to loopback, private and link-local addresses.
    pub dangerously_allow_local_ip: bool,
    /// `Content-Security-Policy` of every optimizer response, so an SVG opened directly cannot run scripts.
    pub content_security_policy: String,
    /// `inline` or `attachment` for the `Content-Disposition` of optimizer responses.
    pub content_disposition_type: String,
    /// Largest accepted source in pixels (width times height); larger images are refused before decoding.
    pub max_pixels: u64,
    /// Largest accepted source width or height in pixels.
    pub max_dimension: u32,
}

/// Formats `[images] formats` accepts.
pub const IMAGE_FORMATS: [&str; 2] = ["image/avif", "image/webp"];

impl Default for ImageConfig {
    fn default() -> Self {
        Self {
            optimize: true,
            concurrency: 0,
            formats: vec!["image/webp".into()],
            device_sizes: vec![640, 750, 828, 1080, 1200, 1920, 2048, 3840],
            image_sizes: vec![16, 32, 48, 64, 96, 128, 256, 384],
            qualities: vec![75],
            remote_patterns: Vec::new(),
            minimum_cache_ttl: 14_400,
            dangerously_allow_svg: false,
            dangerously_allow_local_ip: false,
            content_security_policy: "script-src 'none'; frame-src 'none'; sandbox;".into(),
            content_disposition_type: "inline".into(),
            max_pixels: 50_000_000,
            max_dimension: 16_384,
        }
    }
}

impl ImageConfig {
    /// Every width `/_volt/image` accepts, ascending: `image_sizes` and `device_sizes` joined.
    pub fn widths(&self) -> Vec<u32> {
        let mut widths: Vec<u32> = self.image_sizes.iter().chain(&self.device_sizes).copied().collect();
        widths.sort_unstable();
        widths.dedup();
        widths
    }

    /// The accepted quality closest to `requested`, preferring the lower one on a tie as Next.js does.
    pub fn closest_quality(&self, requested: u8) -> u8 {
        self.qualities.iter().copied().min_by_key(|q| q.abs_diff(requested)).unwrap_or(75)
    }

    /// Whether a remote URL matches one of `remote_patterns`.
    pub fn allows_remote(&self, url: &RemoteUrl) -> bool {
        self.remote_patterns.iter().any(|pattern| pattern.matches(url))
    }

    pub(super) fn validate(&mut self) -> Result<(), String> {
        if let Some(bad) = self.formats.iter().find(|f| !IMAGE_FORMATS.contains(&f.as_str())) {
            return Err(format!("images.formats: `{bad}` is not one of {IMAGE_FORMATS:?}"));
        }
        for (name, sizes) in [("device_sizes", &mut self.device_sizes), ("image_sizes", &mut self.image_sizes)] {
            if let Some(bad) = sizes.iter().find(|w| !(1..=10_000).contains(*w)) {
                return Err(format!("images.{name}: {bad} is not a width between 1 and 10000"));
            }
            sizes.sort_unstable();
            sizes.dedup();
        }
        if self.device_sizes.is_empty() {
            return Err("images.device_sizes must list at least one width".into());
        }
        if let Some(bad) = self.qualities.iter().find(|q| !(1..=100).contains(*q)) {
            return Err(format!("images.qualities: {bad} is not a quality between 1 and 100"));
        }
        self.qualities.sort_unstable();
        self.qualities.dedup();
        if self.qualities.is_empty() {
            return Err("images.qualities must list at least one quality".into());
        }
        if !matches!(self.content_disposition_type.as_str(), "inline" | "attachment") {
            return Err("images.content_disposition_type must be `inline` or `attachment`".into());
        }
        for (i, pattern) in self.remote_patterns.iter_mut().enumerate() {
            pattern.validate().map_err(|e| format!("images.remote_patterns[{i}]: {e}"))?;
        }
        Ok(())
    }
}

/// One `[[images.remote_patterns]]` entry, matched like Next.js `remotePatterns`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemotePattern {
    /// `http` or `https`; either when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
    /// Host name; `*.example.com` matches one subdomain level, `**.example.com` any number.
    pub hostname: String,
    /// Exact port; any port when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    /// Path glob: `*` matches within a segment, `**` across segments. Every path when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pathname: Option<String>,
    /// Exact query string including `?`; any query when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
}

impl RemotePattern {
    pub(super) fn validate(&mut self) -> Result<(), String> {
        if let Some(protocol) = &mut self.protocol {
            *protocol = protocol.trim_end_matches(':').to_ascii_lowercase();
            if !matches!(protocol.as_str(), "http" | "https") {
                return Err(format!("protocol `{protocol}` must be `http` or `https`"));
            }
        }
        self.hostname = self.hostname.to_ascii_lowercase();
        if self.hostname.is_empty() || self.hostname.contains(['/', ':', '@']) {
            return Err(format!("hostname `{}` is not a host name", self.hostname));
        }
        if self.pathname.as_deref().is_some_and(|p| !p.starts_with('/')) {
            return Err("pathname must start with `/`".into());
        }
        Ok(())
    }

    /// Whether `url` is covered by this pattern.
    pub fn matches(&self, url: &RemoteUrl) -> bool {
        self.protocol.as_deref().is_none_or(|p| p == url.protocol)
            && self.port.is_none_or(|p| Some(p) == url.port)
            && glob_match(&self.hostname, &url.hostname, b'.')
            && glob_match(self.pathname.as_deref().unwrap_or("**"), &url.pathname, b'/')
            && self.search.as_deref().is_none_or(|s| s == url.search)
    }
}

/// The parts of an absolute `http(s)` URL that remote patterns look at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteUrl {
    pub protocol: String,
    pub hostname: String,
    pub port: Option<u16>,
    pub pathname: String,
    /// The query including `?`, or empty.
    pub search: String,
}

impl RemoteUrl {
    /// Parses `http(s)://host[:port]/path?query`. Credentials, IPv6 literals, backslashes, dot segments (also
    /// percent-encoded, which WHATWG parsers and many servers normalize) and encoded slashes are rejected, so the
    /// path that was matched is the one the origin serves.
    pub fn parse(url: &str) -> Option<Self> {
        let (protocol, rest) = url.split_once("://")?;
        let protocol = protocol.to_ascii_lowercase();
        if !matches!(protocol.as_str(), "http" | "https") {
            return None;
        }
        let rest = rest.split('#').next().unwrap_or(rest);
        if rest.contains(['\\', ' ']) {
            return None;
        }
        let (authority, tail) = rest.split_at(rest.find(['/', '?']).unwrap_or(rest.len()));
        let (hostname, port) = match authority.rsplit_once(':') {
            Some((host, port)) => (host, Some(port.parse::<u16>().ok()?)),
            None => (authority, None),
        };
        if hostname.is_empty() || !hostname.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')) {
            return None;
        }
        let (pathname, search) = tail.split_at(tail.find('?').unwrap_or(tail.len()));
        let lower = pathname.to_ascii_lowercase();
        if lower.contains("%2f") || lower.contains("%5c") {
            return None;
        }
        if lower.split('/').any(|segment| matches!(segment.replace("%2e", ".").as_str(), "." | "..")) {
            return None;
        }
        Some(Self {
            protocol,
            hostname: hostname.to_ascii_lowercase(),
            port,
            pathname: if pathname.is_empty() { "/".into() } else { pathname.into() },
            search: if search == "?" { String::new() } else { search.into() },
        })
    }

    /// The URL to fetch, rebuilt from the parsed parts.
    pub fn href(&self) -> String {
        let port = self.port.map(|p| format!(":{p}")).unwrap_or_default();
        format!("{}://{}{port}{}{}", self.protocol, self.hostname, self.pathname, self.search)
    }
}

/// Glob match where `**` spans separators and `*` stays within one part. Runs in O(pattern x text) without
/// compiling anything, as it is evaluated for every remote image request.
fn glob_match(pattern: &str, text: &str, separator: u8) -> bool {
    let text = text.as_bytes();
    // `matched[j]`: the pattern consumed so far matches `text[..j]`.
    let mut matched = vec![false; text.len() + 1];
    matched[0] = true;
    let mut rest = pattern.as_bytes();
    while let Some(&first) = rest.first() {
        let mut next = vec![false; text.len() + 1];
        if rest.starts_with(b"**") {
            for j in 0..=text.len() {
                next[j] = matched[j] || (j > 0 && next[j - 1]);
            }
            rest = &rest[2..];
        } else if first == b'*' {
            for j in 0..=text.len() {
                next[j] = matched[j] || (j > 0 && next[j - 1] && text[j - 1] != separator);
            }
            rest = &rest[1..];
        } else {
            for j in 0..text.len() {
                next[j + 1] = matched[j] && text[j] == first;
            }
            rest = &rest[1..];
        }
        matched = next;
    }
    matched[text.len()]
}
