//! What `revalidate_*` calls purge from the page caches of the running servers.

use std::sync::{Arc, Weak};

use super::{CACHES, PageCache};
use crate::manifest::same_path;
use crate::router::RoutePattern;

/// What a revalidation call targets.
pub(crate) enum Target {
    /// One path, or every path of a route pattern such as `/blog/[slug]`.
    Path(String),
    /// A path and everything below it.
    Prefix(String),
    /// Every page rendered with a cache tag.
    Tag(String),
}

impl Target {
    fn matches(&self, path: &str) -> bool {
        match self {
            Self::Path(target) if target.contains('[') => RoutePattern::parse(target).matches(path).is_some(),
            Self::Path(target) => same_path(target, path),
            Self::Prefix(prefix) => {
                let prefix = prefix.trim_end_matches('/');
                prefix.is_empty() || same_path(prefix, path) || path.starts_with(&format!("{prefix}/"))
            }
            Self::Tag(_) => false,
        }
    }

    /// Purges matching entries of `cache`. A locale prefix (`/de/about`) limits the purge to that
    /// locale; an unprefixed target purges every locale.
    pub(crate) fn apply(&self, cache: &PageCache) -> usize {
        let target = match self {
            Self::Tag(tag) => return cache.invalidate_tag(tag),
            Self::Path(target) | Self::Prefix(target) => target,
        };
        let (locale, rest) = cache.i18n.split(target);
        let scoped = match self {
            Self::Prefix(_) => Self::Prefix(rest.to_owned()),
            _ => Self::Path(rest.to_owned()),
        };
        cache.invalidate(|path, entry| locale.is_none_or(|locale| locale == entry) && scoped.matches(path))
    }

    fn apply_all(&self) -> usize {
        let caches: Vec<Arc<PageCache>> =
            CACHES.lock().map(|c| c.iter().filter_map(Weak::upgrade).collect()).unwrap_or_default();
        caches.iter().map(|cache| self.apply(cache)).sum()
    }
}

/// Purges the cached page at `path` (an app path such as `/blog/hello`, without the base path)
/// so the next request renders it again. A route pattern like `/blog/[slug]` purges all its pages.
/// Returns the number of purged entries.
pub fn revalidate_path(path: &str) -> usize {
    Target::Path(path.to_owned()).apply_all()
}

/// Purges every cached page at or below `prefix`, e.g. everything under a layout.
pub fn revalidate_prefix(prefix: &str) -> usize {
    Target::Prefix(prefix.to_owned()).apply_all()
}

/// Purges every cached page whose loaders called `ctx.cache_tag(tag)`, on every server in the process.
pub fn revalidate_tag(tag: &str) -> usize {
    Target::Tag(tag.to_owned()).apply_all()
}
