//! `volt.toml` configuration shared by the runtime and the CLI.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

mod i18n;
mod images;
mod server;

pub use i18n::{I18nConfig, LOCALE_COOKIES};
pub use images::{IMAGE_FORMATS, ImageConfig, RemotePattern, RemoteUrl};
pub use server::{DEFAULT_BOTS, DEFAULT_MAX_WORKERS, ServerConfig};

pub const CONFIG_FILE: &str = "volt.toml";
pub const OUT_DIR: &str = ".volt";

static DEV: OnceLock<bool> = OnceLock::new();
static EXPORT: OnceLock<bool> = OnceLock::new();

/// True when running under `volt dev`.
pub fn is_dev() -> bool {
    *DEV.get_or_init(|| std::env::var("VOLT_DEV").is_ok_and(|v| v == "1"))
}

/// True while `volt export` builds a static site.
pub fn is_export() -> bool {
    *EXPORT.get_or_init(|| std::env::var("VOLT_EXPORT").is_ok_and(|v| v == "1"))
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub site: SiteConfig,
    pub server: ServerConfig,
    pub build: BuildConfig,
    pub seo: SeoConfig,
    pub images: ImageConfig,
    pub i18n: I18nConfig,
    pub headers: BTreeMap<String, String>,
    pub redirects: Vec<Redirect>,
    pub rewrites: Vec<Rewrite>,
    #[serde(skip)]
    pub root: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SiteConfig {
    pub name: String,
    /// Canonical origin, e.g. `https://example.com`. Used for sitemaps, canonical and Open Graph URLs.
    pub url: String,
    pub language: String,
}

impl Default for SiteConfig {
    fn default() -> Self {
        Self { name: "volt app".into(), url: "http://localhost:3000".into(), language: "en".into() }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BuildConfig {
    pub minify: bool,
    pub sourcemap: bool,
    /// Prerendering of routes without loaders, including `generateStaticParams` paths.
    pub prerender: bool,
    pub aliases: BTreeMap<String, String>,
    pub define: BTreeMap<String, String>,
    /// URL prefix the app is mounted under, e.g. `/docs`.
    pub base_path: String,
    /// `true` serves `/about/`, `false` serves `/about`; the other form redirects with 308.
    pub trailing_slash: bool,
    /// Output directory of `volt export`, relative to the project root.
    pub export_dir: String,
}

impl Default for BuildConfig {
    fn default() -> Self {
        Self {
            minify: true,
            sourcemap: false,
            prerender: true,
            aliases: BTreeMap::new(),
            define: BTreeMap::new(),
            base_path: String::new(),
            trailing_slash: false,
            export_dir: "out".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SeoConfig {
    pub sitemap: bool,
    pub robots: bool,
    pub llms: bool,
    pub disallow: Vec<String>,
}

impl Default for SeoConfig {
    fn default() -> Self {
        Self { sitemap: true, robots: true, llms: true, disallow: Vec::new() }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Redirect {
    pub source: String,
    pub destination: String,
    #[serde(default)]
    pub permanent: bool,
    /// With `[i18n]`, the source also matches below every locale prefix and the destination keeps
    /// that locale. `false` matches the full path as written.
    #[serde(default = "matches_locales")]
    pub locale: bool,
}

fn matches_locales() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rewrite {
    pub source: String,
    pub destination: String,
}

#[derive(Debug)]
pub struct ConfigError(pub String);

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    /// Loads `volt.toml` from `root`, falling back to defaults, then applies env overrides.
    pub fn load(root: &Path) -> Result<Self, ConfigError> {
        let path = root.join(CONFIG_FILE);
        let mut config: Self = match std::fs::read_to_string(&path) {
            Ok(text) => toml::from_str(&text).map_err(|e| ConfigError(format!("{}: {e}", path.display())))?,
            Err(_) => Self::default(),
        };
        config.root = root.to_path_buf();
        config.build.base_path = normalize_base_path(&config.build.base_path)
            .ok_or_else(|| ConfigError(format!("{}: build.base_path must start with `/`", path.display())))?;
        if !is_subdirectory(&config.build.export_dir) {
            return Err(ConfigError(format!(
                "{}: build.export_dir must be a relative path inside the project, without `..`",
                path.display()
            )));
        }
        config.server.bot_pattern().map_err(|e| ConfigError(format!("{}: {e}", path.display())))?;
        config.i18n.validate().map_err(|e| ConfigError(format!("{}: {e}", path.display())))?;
        config.images.validate().map_err(|e| ConfigError(format!("{}: {e}", path.display())))?;
        config.apply_env();
        Ok(config)
    }

    fn apply_env(&mut self) {
        if let Some(port) = std::env::var("PORT").ok().and_then(|p| p.parse().ok()) {
            self.server.port = port;
        }
        if let Ok(host) = std::env::var("HOST") {
            self.server.host = host;
        }
        if let Ok(url) = std::env::var("VOLT_SITE_URL") {
            self.site.url = url;
        }
    }

    pub fn out_dir(&self) -> PathBuf {
        std::env::var_os("VOLT_OUT_DIR").map(PathBuf::from).unwrap_or_else(|| self.root.join(OUT_DIR))
    }

    pub fn public_dir(&self) -> PathBuf {
        self.root.join("public")
    }

    /// Most render workers: `[server] workers`, else the CPU count up to [`DEFAULT_MAX_WORKERS`].
    pub fn workers(&self) -> usize {
        match self.server.workers {
            0 => std::thread::available_parallelism().map_or(2, usize::from).min(DEFAULT_MAX_WORKERS),
            n => n,
        }
    }

    /// Size of the render pool: `min_workers` up to [`Config::workers`].
    pub fn pool_size(&self) -> crate::ssr::PoolSize {
        let max = self.workers();
        crate::ssr::PoolSize {
            min: self.server.min_workers.clamp(1, max.max(1)),
            max,
            idle: std::time::Duration::from_secs(self.server.worker_idle_secs.max(1)),
        }
    }

    pub fn site_url(&self) -> &str {
        self.site.url.trim_end_matches('/')
    }

    pub fn export_dir(&self) -> PathBuf {
        self.root.join(&self.build.export_dir)
    }

    /// `[build] base_path` without a trailing slash; empty when the app is mounted at `/`.
    pub fn base_path(&self) -> &str {
        &self.build.base_path
    }

    /// Locale of pages served without a locale prefix: `[i18n] default_locale`, else `[site] language`.
    pub fn default_locale(&self) -> &str {
        if self.i18n.is_enabled() { &self.i18n.default_locale } else { &self.site.language }
    }

    /// Splits a localized app path into its locale (the default one when unprefixed) and the route path.
    pub fn split_locale<'a>(&self, path: &'a str) -> (&str, &'a str) {
        match self.i18n.split(path) {
            (Some(locale), rest) => (locale, rest),
            (None, rest) => (self.default_locale(), rest),
        }
    }

    /// URL prefix of hashed build assets, including the base path.
    pub fn static_prefix(&self) -> String {
        format!("{}{}", self.base_path(), crate::manifest::STATIC_PREFIX)
    }

    /// Turns a request path into an app path: strips the base path and any trailing slash.
    /// Returns `None` for paths outside the base path.
    pub fn app_path<'a>(&self, path: &'a str) -> Option<&'a str> {
        let base = self.base_path();
        let path = match path.strip_prefix(base) {
            Some(rest) if base.is_empty() || rest.is_empty() || rest.starts_with('/') => rest,
            _ => return None,
        };
        let trimmed = path.trim_end_matches('/');
        Some(if trimmed.is_empty() { "/" } else { trimmed })
    }

    /// App path that `request_path` should redirect to under `trailing_slash`, or `None` when it
    /// is already canonical. Leading slashes and backslashes collapse to one `/`, so the result
    /// can never be read as a protocol-relative URL to another host.
    pub fn canonical_path(&self, request_path: &str) -> Option<String> {
        let app = self.app_path(request_path)?;
        let local = format!("/{}", app.trim_start_matches(['/', '\\']));
        (self.public_path(&local) != request_path).then_some(local)
    }

    /// Public URL of a local href: prefixes the base path and applies the trailing slash policy.
    /// External URLs and relative hrefs are returned unchanged.
    pub fn public_path(&self, href: &str) -> String {
        if !href.starts_with('/') || href.starts_with("//") {
            return href.to_owned();
        }
        // Browsers read `/\host` as `//host`: collapse the leading slashes so the result stays on this site.
        let collapsed;
        let href = if href.starts_with("/\\") {
            collapsed = format!("/{}", href.trim_start_matches(['/', '\\']));
            collapsed.as_str()
        } else {
            href
        };
        let (path, rest) = href.split_at(href.find(['?', '#']).unwrap_or(href.len()));
        let trimmed = path.trim_end_matches('/');
        let file = trimmed.rsplit('/').next().is_some_and(|last| last.contains('.'));
        let path = if trimmed.is_empty() {
            if self.build.trailing_slash || self.base_path().is_empty() { "/" } else { "" }.to_owned()
        } else if self.build.trailing_slash && !file {
            format!("{trimmed}/")
        } else {
            trimmed.to_owned()
        };
        format!("{}{path}{rest}", self.base_path())
    }
}

/// `volt export` empties this directory, so it may only name a directory below the project root.
fn is_subdirectory(raw: &str) -> bool {
    let path = Path::new(raw);
    path.components().any(|c| matches!(c, Component::Normal(_)))
        && path.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

fn normalize_base_path(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Some(String::new());
    }
    trimmed.starts_with('/').then(|| trimmed.to_owned())
}

#[cfg(test)]
mod tests;
