//! What a scan of `app/` and `pages/` produces: routes, their segments, slots and modules.

use std::path::{Path, PathBuf};

use anyhow::Result;
use voltrs::manifest::{Intercept, SlotEntry};
use voltrs::router::RoutePattern;

use super::*;
use crate::metadata::File;

/// A route module: a user file or a built-in default from `volt-rs/internal/defaults`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Module {
    File(PathBuf),
    Builtin(&'static str),
}

#[derive(Debug, Clone, Default)]
pub struct Segment {
    /// Directory key relative to `app/`: `/` for the root, `/dashboard`, `/@modal/(.)photos`.
    pub key: String,
    pub layout: Option<Module>,
    pub loading: Option<Module>,
    pub error: Option<Module>,
    pub not_found: Option<Module>,
    pub forbidden: Option<Module>,
    pub unauthorized: Option<Module>,
    pub template: Option<Module>,
    /// Directory names from the app root to this segment, groups and dynamic segments included.
    pub path: Vec<String>,
    /// Metadata files (`icon.png`, `opengraph-image.jpg`, ...) applying to every route below.
    pub files: Vec<File>,
    /// Parallel route slots (`@name` folders) passed to the layout next to `children`.
    pub slots: Vec<Slot>,
}

impl Segment {
    pub(super) fn read(dir: &Path, place: &Place) -> Result<Self> {
        let path = place.path.clone();
        let url: String = path.iter().map(|part| format!("/{part}")).collect();
        // Metadata files belong to URL segments, which slot and interception folders are not.
        let files = if place.in_slot || place.intercept.is_some() {
            Vec::new()
        } else {
            File::scan(dir, &url, path.is_empty())?
        };
        Ok(Self {
            key: place.key(),
            slots: Vec::new(),
            layout: find(dir, "layout"),
            loading: find(dir, "loading"),
            error: find(dir, "error"),
            not_found: find(dir, "not-found"),
            forbidden: find(dir, "forbidden"),
            unauthorized: find(dir, "unauthorized"),
            template: find(dir, "template"),
            files,
            path,
        })
    }

    pub(super) fn is_empty(&self) -> bool {
        self.layout.is_none()
            && self.loading.is_none()
            && self.error.is_none()
            && self.not_found.is_none()
            && self.forbidden.is_none()
            && self.unauthorized.is_none()
            && self.template.is_none()
            && self.files.is_empty()
            && self.slots.is_empty()
    }

    pub fn modules(&self) -> [(&'static str, Option<&Module>); 7] {
        [
            ("layout", self.layout.as_ref()),
            ("loading", self.loading.as_ref()),
            ("error", self.error.as_ref()),
            ("notFound", self.not_found.as_ref()),
            ("forbidden", self.forbidden.as_ref()),
            ("unauthorized", self.unauthorized.as_ref()),
            ("template", self.template.as_ref()),
        ]
    }
}

/// A parallel route slot: an `@name` folder with its own pages, rendered as the `name` prop of the layout.
#[derive(Debug, Clone)]
pub struct Slot {
    pub name: String,
    /// Directory key, e.g. `/dashboard/@team`.
    pub key: String,
    /// Rendered when no page of the slot matches the URL.
    pub default: Option<Module>,
    pub routes: Vec<SlotRoute>,
}

impl Slot {
    /// The manifest entry the server resolves the slot with; `segment` is the key of the layout's directory.
    pub fn entry(&self, segment: &str) -> SlotEntry {
        SlotEntry {
            key: self.key.clone(),
            segment: segment.to_owned(),
            default: self.default.is_some(),
            routes: self
                .routes
                .iter()
                .map(|r| voltrs::manifest::SlotRoute {
                    id: r.id.clone(),
                    pattern: r.pattern.clone(),
                    intercept: r.intercept,
                    segments: r.dirs.clone(),
                    not_found: r.segments.iter().any(|s| s.not_found.is_some()),
                    error: r.segments.iter().any(|s| s.error.is_some()),
                })
                .collect(),
        }
    }
}

/// A page inside a slot.
#[derive(Debug, Clone)]
pub struct SlotRoute {
    /// Directory path with groups removed, e.g. `/@modal/(.)photos/[id]`; loaders register under it.
    pub id: String,
    /// URL pattern the page matches.
    pub pattern: String,
    /// Inside an interception folder: matches only on client navigations.
    pub intercept: bool,
    /// Directory keys from the slot folder to the page.
    pub dirs: Vec<String>,
    /// Segments inside the slot, outermost first.
    pub segments: Vec<Segment>,
    pub page: Module,
}

/// Which router renders a route.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    App,
    /// Rendered inside the custom document, wrapped by `_app`.
    Pages {
        app: Module,
    },
}

#[derive(Debug, Clone)]
pub struct Route {
    pub id: String,
    pub kind: Kind,
    pub segments: Vec<Segment>,
    pub page: Module,
    /// Directory names from the app root to the page, for `useSelectedLayoutSegment`.
    pub path: Vec<String>,
    /// Metadata files next to the page; they take precedence over the page's own metadata.
    pub files: Vec<File>,
    /// `app/global-error.tsx`, rendered instead of the root layout when it fails.
    pub global_error: Option<Module>,
    /// Directory keys from `app/` to the page, including directories without special files.
    pub dirs: Vec<String>,
    /// Set on routes inside an interception folder (`(.)x`, `(..)x`, `(...)x`).
    pub intercept: Option<Intercept>,
    /// Key of the directory whose `default` page this route renders, for URLs that only exist in its slots.
    pub fallback: Option<String>,
}

impl Route {
    pub fn is_pages(&self) -> bool {
        matches!(self.kind, Kind::Pages { .. })
    }

    pub fn is_special(&self) -> bool {
        self.id.starts_with("/_")
    }

    pub fn is_dynamic(&self) -> bool {
        RoutePattern::parse(&self.id).is_dynamic()
    }

    /// Every slot the route can render, with the key of the directory whose layout receives it.
    pub fn slots(&self) -> Vec<(&str, &Slot)> {
        let mut out = Vec::new();
        let mut pending: Vec<&Segment> = self.segments.iter().collect();
        while let Some(segment) = pending.pop() {
            for slot in &segment.slots {
                out.push((segment.key.as_str(), slot));
                pending.extend(slot.routes.iter().flat_map(|r| &r.segments));
            }
        }
        out
    }

    pub(super) fn new(id: &str, kind: Kind, segments: Vec<Segment>, page: Module) -> Self {
        Self {
            id: id.into(),
            kind,
            segments,
            page,
            path: Vec::new(),
            files: Vec::new(),
            global_error: None,
            dirs: Vec::new(),
            intercept: None,
            fallback: None,
        }
    }
}
