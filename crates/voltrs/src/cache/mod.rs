//! In-memory cache for prerendered and revalidated pages, with stale-while-revalidate,
//! on-demand invalidation and a byte budget for pages rendered on demand.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock, Weak};
use std::time::{Duration, Instant};

use http::{HeaderValue, header};
use serde_json::Value;

use crate::config::{Config, I18nConfig};
use crate::manifest::{RouteEntry, prerender_file};
use crate::response::Response;

mod target;

pub(crate) use target::Target;
pub use target::{revalidate_path, revalidate_prefix, revalidate_tag};

/// Caches of the running servers, reached by [`revalidate_path`], [`revalidate_prefix`] and [`revalidate_tag`].
pub(super) static CACHES: Mutex<Vec<Weak<PageCache>>> = Mutex::new(Vec::new());

/// A cached page and the Pages Router props it was rendered with.
#[derive(Clone)]
pub struct CachedPage {
    pub response: Response,
    pub data: Option<Value>,
    /// Tags set with `ctx.cache_tag` while the page was rendered, for [`revalidate_tag`].
    pub tags: Vec<String>,
}

struct Entry {
    page: CachedPage,
    expires: Option<Instant>,
    size: usize,
    used: AtomicU64,
}

#[derive(Default)]
struct Entries {
    map: HashMap<String, Entry>,
    /// Keys of build-time paths: never evicted and not counted against the budget.
    pinned: HashSet<String>,
    /// Bytes held by entries that are not pinned.
    bytes: usize,
}

impl Entries {
    fn remove(&mut self, key: &str) {
        if let Some(entry) = self.map.remove(key)
            && !self.pinned.contains(key)
        {
            self.bytes -= entry.size;
        }
    }

    fn insert(&mut self, key: String, entry: Entry, capacity: usize) {
        self.remove(&key);
        if !self.pinned.contains(&key) {
            if entry.size > capacity {
                return;
            }
            self.bytes += entry.size;
        }
        self.map.insert(key, entry);
        while self.bytes > capacity && self.evict_one() {}
    }

    fn evict_one(&mut self) -> bool {
        let oldest = self
            .map
            .iter()
            .filter(|(key, _)| !self.pinned.contains(*key))
            .min_by_key(|(_, entry)| entry.used.load(Ordering::Relaxed))
            .map(|(key, _)| key.clone());
        match oldest {
            Some(key) => {
                self.remove(&key);
                true
            }
            None => false,
        }
    }
}

/// Result of a cache lookup.
pub enum Lookup {
    Fresh(CachedPage),
    /// Past its `revalidate` time. `refresh` is true for exactly one caller until the entry is replaced.
    Stale {
        page: CachedPage,
        refresh: bool,
    },
    Miss,
}

/// Taken before rendering, so a render that started before an invalidation is not stored.
#[derive(Clone, Copy)]
pub struct Ticket(u64);

/// Pages keyed by path and query. Build-time paths stay resident; pages rendered on demand share
/// a byte budget and the least recently used ones are evicted first.
pub struct PageCache {
    entries: RwLock<Entries>,
    refreshing: Mutex<HashSet<String>>,
    capacity: usize,
    clock: AtomicU64,
    epoch: AtomicU64,
    /// Locales of the server, so revalidating `/de/about` purges only the German entry.
    i18n: I18nConfig,
}

/// Cache key of a request: route path (without its locale prefix), raw query string and locale.
/// Keeping the locale out of the path lets revalidation by path purge every locale variant.
pub fn key(path: &str, query: &str, locale: &str) -> String {
    format!("{path}?{query}#{locale}")
}

/// Route path and locale of a cache key.
fn key_parts(key: &str) -> (&str, &str) {
    let path = key.split_once('?').map_or(key, |(path, _)| path);
    (path, key.rsplit_once('#').map_or("", |(_, locale)| locale))
}

/// `Cache-Control` of a cached page: long-lived when static, `s-maxage` when revalidated every `revalidate` seconds.
pub fn cache_control(revalidate: Option<u64>) -> HeaderValue {
    match revalidate {
        Some(seconds) => {
            HeaderValue::from_str(&format!("public, max-age=0, s-maxage={seconds}, stale-while-revalidate"))
                .unwrap_or(HeaderValue::from_static("public, max-age=0, must-revalidate"))
        }
        None => HeaderValue::from_static("public, max-age=0, s-maxage=31536000, stale-while-revalidate"),
    }
}

impl PageCache {
    /// A cache holding at most `capacity` bytes of pages rendered on demand.
    pub fn new(capacity: usize) -> Self {
        Self {
            entries: RwLock::default(),
            refreshing: Mutex::default(),
            capacity,
            clock: AtomicU64::new(0),
            epoch: AtomicU64::new(0),
            i18n: I18nConfig::default(),
        }
    }

    /// Creates a cache reachable from the global revalidation functions.
    pub fn shared(capacity: usize, i18n: I18nConfig) -> Arc<Self> {
        let cache = Arc::new(Self { i18n, ..Self::new(capacity) });
        if let Ok(mut caches) = CACHES.lock() {
            caches.retain(|c| c.strong_count() > 0);
            caches.push(Arc::downgrade(&cache));
        }
        cache
    }

    pub fn get(&self, key: &str) -> Lookup {
        let Ok(entries) = self.entries.read() else {
            return Lookup::Miss;
        };
        let Some(entry) = entries.map.get(key) else {
            return Lookup::Miss;
        };
        entry.used.store(self.tick(), Ordering::Relaxed);
        match entry.expires {
            Some(expires) if Instant::now() >= expires => {
                let refresh = self.refreshing.lock().is_ok_and(|mut set| set.insert(key.to_owned()));
                Lookup::Stale { page: entry.page.clone(), refresh }
            }
            _ => Lookup::Fresh(entry.page.clone()),
        }
    }

    pub fn ticket(&self) -> Ticket {
        Ticket(self.epoch.load(Ordering::Acquire))
    }

    /// Stores a rendered page unless the cache was invalidated after `ticket` was taken.
    pub fn put(&self, key: String, page: &CachedPage, ttl: Option<Duration>, ticket: Ticket) {
        self.release(&key);
        let Ok(mut entries) = self.entries.write() else {
            return;
        };
        if self.epoch.load(Ordering::Acquire) == ticket.0 {
            let entry = self.entry(&key, page, ttl);
            entries.insert(key, entry, self.capacity);
        }
    }

    pub fn remove(&self, key: &str) {
        self.release(key);
        if let Ok(mut entries) = self.entries.write() {
            entries.remove(key);
        }
    }

    /// Lets the next stale lookup trigger a refresh again, e.g. after a failed regeneration.
    pub fn release(&self, key: &str) {
        if let Ok(mut set) = self.refreshing.lock() {
            set.remove(key);
        }
    }

    /// Drops every entry whose `(route path, locale)` satisfies `matches`; the next request renders it again.
    pub fn invalidate(&self, matches: impl Fn(&str, &str) -> bool) -> usize {
        self.invalidate_entries(|key, _| {
            let (path, locale) = key_parts(key);
            matches(path, locale)
        })
    }

    /// Drops every entry rendered with `tag`.
    pub fn invalidate_tag(&self, tag: &str) -> usize {
        self.invalidate_entries(|_, page| page.tags.iter().any(|t| t == tag))
    }

    fn invalidate_entries(&self, matches: impl Fn(&str, &CachedPage) -> bool) -> usize {
        let Ok(mut entries) = self.entries.write() else {
            return 0;
        };
        self.epoch.fetch_add(1, Ordering::AcqRel);
        let keys: Vec<String> =
            entries.map.iter().filter(|(key, entry)| matches(key, &entry.page)).map(|(key, _)| key.clone()).collect();
        for key in &keys {
            entries.remove(key);
        }
        keys.len()
    }

    /// Loads the HTML (and Pages Router props) that `volt build` prerendered and pins it.
    pub fn preload(&self, routes: &[RouteEntry], out_dir: &Path, config: &Config) {
        let Ok(mut entries) = self.entries.write() else {
            return;
        };
        for route in routes {
            for path in &route.prerendered {
                let Some(file) = prerender_file(path, "html") else {
                    continue;
                };
                let Ok(html) = std::fs::read_to_string(out_dir.join(file)) else {
                    continue;
                };
                let response = Response::html(html).header(header::CACHE_CONTROL, cache_control(route.revalidate));
                let state = Self::prerendered_state(out_dir, path);
                let tags = state.as_ref().map(Self::state_tags).unwrap_or_default();
                let data =
                    route.static_props.then(|| state.and_then(|mut s| Some(s.get_mut("data")?.take()))).flatten();
                let (locale, route_path) = config.split_locale(path);
                let key = key(route_path, "", locale);
                let entry =
                    self.entry(&key, &CachedPage { response, data, tags }, route.revalidate.map(Duration::from_secs));
                entries.remove(&key);
                entries.pinned.insert(key.clone());
                entries.insert(key, entry, self.capacity);
            }
        }
    }

    /// The route data file written next to a prerendered page.
    fn prerendered_state(out_dir: &Path, path: &str) -> Option<Value> {
        let bytes = std::fs::read(out_dir.join(prerender_file(path, "json")?)).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    fn state_tags(state: &Value) -> Vec<String> {
        let tags = state.get("tags").and_then(Value::as_array);
        tags.into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()
    }

    fn entry(&self, key: &str, page: &CachedPage, ttl: Option<Duration>) -> Entry {
        let props = page.data.as_ref().map_or(0, |data| data.to_string().len());
        Entry {
            page: page.clone(),
            expires: ttl.map(|ttl| Instant::now() + ttl),
            size: key.len() + page.response.body.len() + props + page.tags.iter().map(String::len).sum::<usize>(),
            used: AtomicU64::new(self.tick()),
        }
    }

    fn tick(&self) -> u64 {
        self.clock.fetch_add(1, Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests;
