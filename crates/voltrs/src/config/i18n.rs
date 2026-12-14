//! `[i18n]`: locale-prefixed routing.

use serde::{Deserialize, Serialize};

/// `[i18n]`: locale-prefixed routing. The default locale is served without a prefix.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct I18nConfig {
    /// Supported locales, e.g. `["en", "de"]`. Empty disables internationalized routing.
    pub locales: Vec<String>,
    /// Locale of unprefixed URLs; the first locale when left empty.
    pub default_locale: String,
    /// Redirects `/` to the visitor's preferred locale (cookie, then `Accept-Language`).
    pub locale_detection: bool,
}

impl Default for I18nConfig {
    fn default() -> Self {
        Self { locales: Vec::new(), default_locale: String::new(), locale_detection: true }
    }
}

/// Cookies holding a visitor's chosen locale, read in this order; the client runtime writes the first.
pub const LOCALE_COOKIES: [&str; 2] = ["VOLT_LOCALE", "NEXT_LOCALE"];

impl I18nConfig {
    pub fn is_enabled(&self) -> bool {
        !self.locales.is_empty()
    }

    pub(super) fn validate(&mut self) -> Result<(), String> {
        if !self.is_enabled() {
            return Ok(());
        }
        if let Some(bad) =
            self.locales.iter().find(|l| l.is_empty() || !l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        {
            return Err(format!("i18n.locales: `{bad}` is not a locale such as `en` or `pt-BR`"));
        }
        // Prefixes match case-insensitively, so `en` and `EN` would make the second unreachable.
        if let Some((i, twin)) = self
            .locales
            .iter()
            .enumerate()
            .find_map(|(i, l)| self.locales[..i].iter().any(|seen| seen.eq_ignore_ascii_case(l)).then_some((i, l)))
        {
            return Err(format!("i18n.locales: `{twin}` is listed twice (entry {})", i + 1));
        }
        if self.default_locale.is_empty() {
            self.default_locale = self.locales[0].clone();
        }
        if !self.locales.contains(&self.default_locale) {
            return Err(format!("i18n.default_locale `{}` is not listed in i18n.locales", self.default_locale));
        }
        Ok(())
    }

    /// The configured spelling of `candidate`, compared case-insensitively.
    pub fn find(&self, candidate: &str) -> Option<&str> {
        self.locales.iter().find(|l| l.eq_ignore_ascii_case(candidate)).map(String::as_str)
    }

    /// Splits an app path into its locale prefix (if any) and the path below it:
    /// `/de/about` is `(Some("de"), "/about")`, `/de` is `(Some("de"), "/")`.
    pub fn split<'a>(&self, path: &'a str) -> (Option<&str>, &'a str) {
        let rest = path.strip_prefix('/').unwrap_or(path);
        let (first, tail) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
        match self.find(first).filter(|_| !first.is_empty()) {
            Some(locale) => (Some(locale), if tail.is_empty() { "/" } else { tail }),
            None => (None, path),
        }
    }

    /// App path of `path` in `locale`: prefixed unless `locale` is the default.
    /// Leading slashes and backslashes collapse to one `/`, so a tail such as `//host` taken from
    /// `/en//host` can never become a protocol-relative URL to another host.
    pub fn localize(&self, locale: &str, path: &str) -> String {
        let path = format!("/{}", path.trim_start_matches(['/', '\\']));
        if !self.is_enabled() || locale == self.default_locale {
            return path;
        }
        match path.as_str() {
            "/" => format!("/{locale}"),
            _ => format!("/{locale}{path}"),
        }
    }

    /// Prefixes a local redirect target with `locale`, leaving external URLs, internal endpoints
    /// and paths that already name a locale alone.
    pub fn localize_href(&self, locale: &str, href: &str) -> String {
        let local = href.starts_with('/') && !href.starts_with("//") && !href.starts_with("/\\");
        if !self.is_enabled() || !local || href.starts_with("/_volt/") || self.split(href).0.is_some() {
            return href.to_owned();
        }
        let (path, rest) = href.split_at(href.find(['?', '#']).unwrap_or(href.len()));
        format!("{}{rest}", self.localize(locale, path))
    }

    /// `(locale, app path)` of every locale variant of an unprefixed path, the default locale first.
    pub fn variants(&self, path: &str) -> Vec<(&str, String)> {
        let default = std::iter::once(self.default_locale.as_str());
        let others = self.locales.iter().map(String::as_str).filter(|l| *l != self.default_locale);
        default.chain(others).map(|locale| (locale, self.localize(locale, path))).collect()
    }

    /// Best supported locale for an `Accept-Language` header, in the header's quality order: each range
    /// takes its exact tag, else its primary language (`de-AT` and `en-US` pick `de` and `en` over a
    /// sibling region), else a locale sharing that language (`pt` picks `pt-BR`).
    pub fn negotiate(&self, accept_language: &str) -> Option<&str> {
        let mut ranges: Vec<(&str, f32)> = accept_language
            .split(',')
            .filter_map(|part| {
                let mut pieces = part.split(';');
                let tag = pieces.next()?.trim();
                let quality = pieces
                    .find_map(|p| p.trim().strip_prefix("q="))
                    .map_or(Some(1.0), |q| q.trim().parse::<f32>().ok())?;
                (!tag.is_empty() && tag != "*" && quality > 0.0).then_some((tag, quality))
            })
            .collect();
        ranges.sort_by(|a, b| b.1.total_cmp(&a.1));
        let primary = |tag: &str| tag.split('-').next().unwrap_or(tag).to_ascii_lowercase();
        ranges.iter().find_map(|(tag, _)| {
            let language = primary(tag);
            self.find(tag)
                .or_else(|| self.find(&language))
                .or_else(|| self.locales.iter().find(|l| primary(l) == language).map(String::as_str))
        })
    }
}
