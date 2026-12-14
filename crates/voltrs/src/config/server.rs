//! `[server]`: address, render workers, limits and bot detection.

use serde::{Deserialize, Serialize};

use super::ConfigError;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    /// Most QuickJS workers rendering React at once. `0` picks the CPU count, at most [`DEFAULT_MAX_WORKERS`].
    pub workers: usize,
    /// Workers kept running while the server is idle; more start when requests queue up.
    pub min_workers: usize,
    /// Seconds a worker above `min_workers` waits for a request before it exits and frees its heap.
    pub worker_idle_secs: u64,
    /// Per-worker heap limit in megabytes.
    pub memory_limit_mb: usize,
    pub compress: bool,
    /// Memory budget in megabytes for pages cached on demand; build-time pages are not counted.
    pub page_cache_mb: usize,
    /// Largest accepted request body (actions, API routes, uploads) in megabytes.
    pub body_limit_mb: usize,
    /// Streams dynamic pages: the shell first, then each Suspense boundary as it resolves.
    /// `false` renders every page to a complete string with `renderToString`.
    pub streaming: bool,
    /// Case-insensitive regular expression of user agents that get the complete document instead of a stream.
    pub bots: String,
    /// Hosts that `fetch` in server code may reach: `api.example.com`, `*.example.com`, `localhost:4000`,
    /// or `*` for every host. Empty allows every host that resolves to a public address.
    pub fetch_allow: Vec<String>,
    /// Time limit of one `fetch` in server code, in seconds.
    pub fetch_timeout_secs: u64,
    /// Keeps the source text of server bundle functions, which `Function.prototype.toString` returns. `false`
    /// saves about 2.5 MB of heap per worker, but `String(fn)` then gives `[native code]`.
    pub function_source: bool,
}

/// Render workers used when `[server] workers` is `0` on machines with more CPUs. Each worker is a QuickJS
/// heap of about 10 MB under load; four keep the whole server under 70 MB while using four cores.
pub const DEFAULT_MAX_WORKERS: usize = 4;

/// Crawlers and link-preview fetchers that should see the whole page in one response.
pub const DEFAULT_BOTS: &str = r"(bot|crawler|spider|crawling)\b|slurp|mediapartners|facebookexternalhit|facebookcatalog|embedly|quora link preview|outbrain|pinterest|vkshare|w3c_validator|whatsapp|skypeuripreview|bingpreview|ia_archiver|yandex|baiduspider|lighthouse|google-inspectiontool";

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "0.0.0.0".into(),
            port: 3000,
            workers: 0,
            min_workers: 1,
            worker_idle_secs: 30,
            memory_limit_mb: 256,
            compress: true,
            page_cache_mb: 50,
            body_limit_mb: 8,
            streaming: true,
            bots: DEFAULT_BOTS.into(),
            fetch_allow: Vec::new(),
            fetch_timeout_secs: 10,
            function_source: true,
        }
    }
}

impl ServerConfig {
    pub fn body_limit(&self) -> usize {
        self.body_limit_mb.saturating_mul(1024 * 1024)
    }

    /// The compiled `bots` pattern; an empty pattern matches no user agent.
    pub fn bot_pattern(&self) -> Result<Option<regex::Regex>, ConfigError> {
        if self.bots.trim().is_empty() {
            return Ok(None);
        }
        regex::RegexBuilder::new(&self.bots)
            .case_insensitive(true)
            .build()
            .map(Some)
            .map_err(|e| ConfigError(format!("server.bots is not a valid regular expression: {e}")))
    }
}
