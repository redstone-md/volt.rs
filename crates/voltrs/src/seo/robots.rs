//! `robots.txt`: the built-in file and the object returned by `app/robots.ts`.

use serde::{Deserialize, Deserializer};

use crate::config::Config;

/// Accepts a single value or an array, as Next.js metadata objects do.
fn one_or_many<'de, D: Deserializer<'de>, T: Deserialize<'de>>(deserializer: D) -> Result<Vec<T>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMany<T> {
        One(T),
        Many(Vec<T>),
    }
    Ok(match Option::<OneOrMany<T>>::deserialize(deserializer)? {
        None => Vec::new(),
        Some(OneOrMany::One(value)) => vec![value],
        Some(OneOrMany::Many(values)) => values,
    })
}

/// The object returned by `app/robots.ts`, as in Next.js.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Robots {
    #[serde(default, deserialize_with = "one_or_many")]
    pub rules: Vec<RobotsRule>,
    #[serde(default, deserialize_with = "one_or_many")]
    pub sitemap: Vec<String>,
    #[serde(default)]
    pub host: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RobotsRule {
    #[serde(default, deserialize_with = "one_or_many")]
    pub user_agent: Vec<String>,
    #[serde(default, deserialize_with = "one_or_many")]
    pub allow: Vec<String>,
    #[serde(default, deserialize_with = "one_or_many")]
    pub disallow: Vec<String>,
    #[serde(default)]
    pub crawl_delay: Option<f64>,
}

impl Robots {
    pub fn render(&self) -> String {
        let mut text = String::new();
        for rule in &self.rules {
            if rule.user_agent.is_empty() {
                text.push_str("User-Agent: *\n");
            }
            for agent in &rule.user_agent {
                text.push_str(&format!("User-Agent: {agent}\n"));
            }
            for path in &rule.allow {
                text.push_str(&format!("Allow: {path}\n"));
            }
            for path in &rule.disallow {
                text.push_str(&format!("Disallow: {path}\n"));
            }
            if let Some(delay) = rule.crawl_delay {
                text.push_str(&format!("Crawl-delay: {delay}\n"));
            }
            text.push('\n');
        }
        if let Some(host) = &self.host {
            text.push_str(&format!("Host: {host}\n"));
        }
        for sitemap in &self.sitemap {
            text.push_str(&format!("Sitemap: {sitemap}\n"));
        }
        text
    }
}

pub fn robots(config: &Config) -> String {
    let mut text = String::from("User-agent: *\nAllow: /\n");
    for path in ["/_volt/action/", "/_volt/data"].iter().copied().chain(config.seo.disallow.iter().map(String::as_str))
    {
        text.push_str(&format!("Disallow: {}{path}\n", config.base_path()));
    }
    if config.seo.sitemap {
        text.push_str(&format!("\nSitemap: {}{}/sitemap.xml\n", config.site_url(), config.base_path()));
    }
    text
}
