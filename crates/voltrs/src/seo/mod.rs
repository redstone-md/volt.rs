//! `sitemap.xml`, `robots.txt`, `llms.txt` and code-defined metadata routes.

use serde::{Deserialize, Serialize};

use crate::config::Config;
use crate::types::{Type, TypeScript};

mod robots;

pub use robots::{Robots, RobotsRule, robots};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ChangeFrequency {
    Always,
    Hourly,
    Daily,
    Weekly,
    Monthly,
    Yearly,
    Never,
}

impl ChangeFrequency {
    fn as_str(self) -> &'static str {
        match self {
            Self::Always => "always",
            Self::Hourly => "hourly",
            Self::Daily => "daily",
            Self::Weekly => "weekly",
            Self::Monthly => "monthly",
            Self::Yearly => "yearly",
            Self::Never => "never",
        }
    }
}

/// One `<url>` of the sitemap. `url` may be a path; it is resolved against `site.url`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SitemapEntry {
    pub url: String,
    #[serde(default)]
    pub last_modified: Option<String>,
    #[serde(default)]
    pub change_frequency: Option<ChangeFrequency>,
    #[serde(default)]
    pub priority: Option<f32>,
}

impl SitemapEntry {
    pub fn new(url: impl Into<String>) -> Self {
        Self { url: url.into(), last_modified: None, change_frequency: None, priority: None }
    }

    pub fn last_modified(mut self, date: impl Into<String>) -> Self {
        self.last_modified = Some(date.into());
        self
    }

    pub fn change_frequency(mut self, frequency: ChangeFrequency) -> Self {
        self.change_frequency = Some(frequency);
        self
    }

    pub fn priority(mut self, priority: f32) -> Self {
        self.priority = Some(priority.clamp(0.0, 1.0));
        self
    }
}

impl Type for SitemapEntry {
    fn ts(ts: &mut TypeScript) -> String {
        ts.named("SitemapEntry", |_| {
            "export interface SitemapEntry { url: string; lastModified?: string | null; changeFrequency?: string | null; priority?: number | null }".into()
        })
    }
}

/// A metadata route defined in code: the default export of `app/<name>.(ts|js)`, evaluated per request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetadataRoute {
    Sitemap,
    Robots,
    Manifest,
}

impl MetadataRoute {
    pub const ALL: [Self; 3] = [Self::Sitemap, Self::Robots, Self::Manifest];

    /// File stem in `app/`, also the name passed to `__VOLT__.metadataRoute`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Sitemap => "sitemap",
            Self::Robots => "robots",
            Self::Manifest => "manifest",
        }
    }

    /// The URL it is served at, relative to the base path.
    pub fn path(self) -> &'static str {
        match self {
            Self::Sitemap => "/sitemap.xml",
            Self::Robots => "/robots.txt",
            Self::Manifest => "/manifest.webmanifest",
        }
    }

    pub fn from_path(path: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|route| route.path() == path)
    }
}

/// The most URLs one sitemap file may list, per the sitemaps.org protocol.
pub const SITEMAP_LIMIT: usize = 50_000;

/// Where the `#[sitemap]` providers' URLs are served when `generateSitemaps` splits the sitemap: a part of its
/// own, so they never push a generated part past [`SITEMAP_LIMIT`], at a path no generated id can take.
pub const PROVIDERS_SITEMAP: &str = "/sitemap-providers.xml";

/// The id of a sitemap that `generateSitemaps` splits off, from its path `/sitemap/<id>.xml`, percent-decoded
/// as [`sitemap_index`] encodes it.
pub fn sitemap_id(path: &str) -> Option<String> {
    let id = path.strip_prefix("/sitemap/")?.strip_suffix(".xml")?;
    let id = percent_encoding::percent_decode_str(id).decode_utf8().ok()?;
    (!id.is_empty() && !id.contains('/')).then(|| id.into_owned())
}

/// The sitemap index served at `/sitemap.xml` when `app/sitemap.ts` exports `generateSitemaps`, listing
/// [`PROVIDERS_SITEMAP`] last when `providers` is set.
pub fn sitemap_index(config: &Config, ids: &[String], providers: bool) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<sitemapindex xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for id in ids {
        let id = percent_encoding::utf8_percent_encode(id, percent_encoding::NON_ALPHANUMERIC);
        let url = absolute(config, &format!("/sitemap/{id}.xml"));
        xml.push_str(&format!("  <sitemap>\n    <loc>{}</loc>\n  </sitemap>\n", escape_xml(&url)));
    }
    if providers {
        let url = absolute(config, PROVIDERS_SITEMAP);
        xml.push_str(&format!("  <sitemap>\n    <loc>{}</loc>\n  </sitemap>\n", escape_xml(&url)));
    }
    xml.push_str("</sitemapindex>\n");
    xml
}

pub fn escape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}

fn absolute(config: &Config, url: &str) -> String {
    if url.starts_with("http://") || url.starts_with("https://") {
        url.to_owned()
    } else {
        format!("{}{}", config.site_url(), config.public_path(&format!("/{}", url.trim_start_matches('/'))))
    }
}

/// A sitemap `<url>`: an entry with its absolute location and its `hreflang` alternates.
struct Location<'a> {
    entry: &'a SitemapEntry,
    url: String,
    alternates: Vec<(String, String)>,
}

/// Every entry once per locale when `[i18n]` is configured. Relative URLs that already carry a locale
/// prefix and absolute URLs are kept as they are; duplicates are listed once.
fn locations<'a>(config: &Config, entries: &'a [SitemapEntry]) -> Vec<Location<'a>> {
    let i18n = &config.i18n;
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for entry in entries {
        let relative = !entry.url.starts_with("http://") && !entry.url.starts_with("https://");
        let path = format!("/{}", entry.url.trim_start_matches('/'));
        if !i18n.is_enabled() || !relative || i18n.split(&path).0.is_some() {
            let url = absolute(config, &entry.url);
            if seen.insert(url.clone()) {
                out.push(Location { entry, url, alternates: Vec::new() });
            }
            continue;
        }
        let variants: Vec<(String, String)> = i18n
            .variants(&path)
            .into_iter()
            .map(|(locale, localized)| (locale.to_owned(), absolute(config, &localized)))
            .collect();
        let mut alternates = variants.clone();
        alternates.push(("x-default".to_owned(), variants[0].1.clone()));
        for (_, url) in variants {
            if seen.insert(url.clone()) {
                out.push(Location { entry, url, alternates: alternates.clone() });
            }
        }
    }
    out
}

pub fn sitemap(config: &Config, entries: &[SitemapEntry]) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\"",
    );
    if config.i18n.is_enabled() {
        xml.push_str(" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\"");
    }
    xml.push_str(">\n");
    for Location { entry, url, alternates } in locations(config, entries) {
        xml.push_str("  <url>\n");
        xml.push_str(&format!("    <loc>{}</loc>\n", escape_xml(&url)));
        for (lang, href) in &alternates {
            xml.push_str(&format!(
                "    <xhtml:link rel=\"alternate\" hreflang=\"{}\" href=\"{}\"/>\n",
                escape_xml(lang),
                escape_xml(href)
            ));
        }
        if let Some(date) = &entry.last_modified {
            xml.push_str(&format!("    <lastmod>{}</lastmod>\n", escape_xml(date)));
        }
        if let Some(frequency) = entry.change_frequency {
            xml.push_str(&format!("    <changefreq>{}</changefreq>\n", frequency.as_str()));
        }
        if let Some(priority) = entry.priority {
            xml.push_str(&format!("    <priority>{priority:.1}</priority>\n"));
        }
        xml.push_str("  </url>\n");
    }
    xml.push_str("</urlset>\n");
    xml
}

pub fn llms(config: &Config, entries: &[SitemapEntry]) -> String {
    let mut text = format!("# {}\n\n> {}\n\n## Pages\n\n", config.site.name, config.site_url());
    for location in locations(config, entries) {
        text.push_str(&format!("- {}\n", location.url));
    }
    text
}

#[cfg(test)]
mod tests;
