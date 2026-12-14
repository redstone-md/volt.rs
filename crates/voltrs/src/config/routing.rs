//! `[[redirects]]` and `[[rewrites]]` entries.

use serde::{Deserialize, Serialize};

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
