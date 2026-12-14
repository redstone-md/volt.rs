//! A table of route patterns that resolves a path to its most specific match.

use super::{Params, RoutePattern};

/// Ordered collection of patterns resolving a path to the most specific match.
#[derive(Debug, Clone)]
pub struct Router<T> {
    routes: Vec<(RoutePattern, T)>,
}

impl<T> Default for Router<T> {
    fn default() -> Self {
        Self { routes: Vec::new() }
    }
}

impl<T> Router<T> {
    pub fn insert(&mut self, pattern: &str, value: T) {
        self.routes.push((RoutePattern::parse(pattern), value));
        self.routes.sort_by_key(|(pattern, _)| pattern.specificity());
    }

    pub fn find(&self, path: &str) -> Option<(&RoutePattern, &T, Params)> {
        self.routes.iter().find_map(|(pattern, value)| pattern.matches(path).map(|params| (pattern, value, params)))
    }

    /// The most specific match among the values that `accept` allows.
    pub fn find_by(&self, path: &str, mut accept: impl FnMut(&T) -> bool) -> Option<(&RoutePattern, &T, Params)> {
        self.routes
            .iter()
            .filter(|(_, value)| accept(value))
            .find_map(|(pattern, value)| pattern.matches(path).map(|params| (pattern, value, params)))
    }

    pub fn iter(&self) -> impl Iterator<Item = (&RoutePattern, &T)> {
        self.routes.iter().map(|(p, v)| (p, v))
    }

    pub fn len(&self) -> usize {
        self.routes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.routes.is_empty()
    }
}

impl<T> FromIterator<(String, T)> for Router<T> {
    fn from_iter<I: IntoIterator<Item = (String, T)>>(iter: I) -> Self {
        let mut router = Self::default();
        for (pattern, value) in iter {
            router.insert(&pattern, value);
        }
        router
    }
}
