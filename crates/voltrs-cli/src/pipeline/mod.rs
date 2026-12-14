//! The build pipeline shared by `volt dev`, `volt build` and `volt export`.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use anyhow::Result;
use voltrs::manifest::{ClientAssets, HandlerEntry, Manifest, RouteEntry, SlotEntry};
use voltrs::sdk::{SERVER_INFO_FILE, Sdk, ServerInfo};

use crate::bundler::{Assets, Bundle};
use crate::css::Css;
use crate::fonts::Fonts;
use crate::hot::Hot;
use crate::media::Media;
use crate::project::Project;
use crate::routes::Route;
use crate::styles::Styles;
use crate::util::hash;

mod prerender;

pub struct Pipeline<'a> {
    project: &'a Project,
    dev: bool,
    /// What the browsers of `volt dev` have loaded, to tell hot updates from reloads.
    hot: Mutex<Hot>,
}

impl<'a> Pipeline<'a> {
    pub fn new(project: &'a Project, dev: bool) -> Self {
        Self { project, dev, hot: Mutex::default() }
    }

    /// Writes `@volt/api` from the Rust server binary, or an empty one for frontend-only apps.
    pub fn sdk(&self, binary: Option<&Path>) -> Result<ServerInfo> {
        let dir = self.project.types_dir();
        match binary {
            Some(binary) => crate::cargo::emit_sdk(binary, &self.project.root, &dir)?,
            None => Sdk::generate().write(&dir)?,
        }
        let text = std::fs::read_to_string(dir.join(SERVER_INFO_FILE))?;
        Ok(serde_json::from_str(&text)?)
    }

    pub async fn frontend(&self, info: &ServerInfo) -> Result<Manifest> {
        let started = Instant::now();
        let routes = self.project.routes()?;
        if !self.dev {
            crate::util::reset_dir(&self.project.static_dir())?;
        }
        let media = Media::new(self.project.static_dir().join("media"), self.project.config.static_prefix());
        let styles = Arc::new(Styles::new(self.project, media.clone())?);
        let fonts = Arc::new(Fonts::new(media.clone(), self.project.cache_dir()));
        let mut bundle = Bundle::new(self.project, &routes, self.dev, Assets { media, styles: styles.clone(), fonts })?;
        if self.project.config.build.rsc {
            bundle.build_rsc().await?;
        }
        let (server, client) = tokio::join!(bundle.server(), bundle.client());
        let (server, client) = (server?, client?);
        let css = Css::new(self.project, &styles, !self.dev).build(&server.css)?;
        let files = routes.iter().flat_map(|r| r.segments.iter().flat_map(|s| &s.files).chain(&r.files));
        let metadata = crate::metadata::write(files, &self.project.out_dir)?;

        let mut manifest = Manifest {
            build_id: String::new(),
            dev: self.dev,
            server: server.file.clone(),
            client: ClientAssets {
                entry: client.entry,
                css: css.into_iter().collect(),
                preload: client.preload,
                fonts: server.fonts,
            },
            routes: routes
                .iter()
                .map(|r| RouteEntry {
                    id: r.id.clone(),
                    chunks: client.routes.get(&r.id).cloned().unwrap_or_default(),
                    dynamic: r.is_dynamic() || Self::has_loader(r, info),
                    pages: r.is_pages(),
                    segments: r.dirs.clone(),
                    intercept: r.intercept.clone(),
                    fallback: r.fallback.clone(),
                    ..RouteEntry::default()
                })
                .collect(),
            metadata,
            metadata_routes: bundle.metadata_routes(),
            slots: Self::slots(&routes),
            handlers: bundle.handlers().iter().map(|h| HandlerEntry { id: h.id.clone(), prerendered: None }).collect(),
            middleware: bundle.middleware().map(|m| m.entry()),
            error: None,
            revision: 0,
            hot: None,
        };
        let fingerprint = format!("{}{}{:?}", manifest.server, manifest.client.entry, manifest.client.css);
        manifest.build_id = hash(fingerprint.as_bytes());
        if self.dev {
            let mut hot = self.hot.lock().map_err(|_| anyhow::anyhow!("dev state poisoned"))?;
            let revision = hot.record(&client.modules, std::mem::take(&mut manifest.build_id));
            manifest.revision = revision.number;
            manifest.hot = revision.hot;
            manifest.build_id = revision.build_id;
        }
        manifest.save(&self.project.out_dir)?;

        if !self.dev {
            let static_handlers = self.apply_route_config(&mut manifest, &routes, info).await?;
            manifest.save(&self.project.out_dir)?;
            if self.project.config.build.prerender || voltrs::config::is_export() {
                self.prerender(&mut manifest, info).await?;
                self.prerender_handlers(&mut manifest, &static_handlers).await?;
            }
            manifest.save(&self.project.out_dir)?;
            let compressed = crate::compress::precompress(&self.project.static_dir())?;
            voltrs::log::ready(&format!("compressed {compressed} assets"));
        }
        voltrs::log::ready(&format!("built {} routes in {}ms", routes.len() - 2, started.elapsed().as_millis()));
        Ok(manifest)
    }

    /// Whether the route or a slot page it renders on document loads has a Rust loader. Intercepting slot pages only
    /// render on client navigations, which always run loaders.
    fn has_loader(route: &Route, info: &ServerInfo) -> bool {
        info.loaders.contains(&route.id)
            || route
                .slots()
                .iter()
                .flat_map(|(_, slot)| &slot.routes)
                .any(|r| !r.intercept && info.loaders.contains(&r.id))
    }

    /// The slots of every route, once each.
    fn slots(routes: &[Route]) -> Vec<SlotEntry> {
        let mut slots = std::collections::BTreeMap::new();
        for (segment, slot) in routes.iter().flat_map(Route::slots) {
            slots.entry(slot.key.clone()).or_insert_with(|| slot.entry(segment));
        }
        slots.into_values().collect()
    }

    /// Keeps the previous build but records the error so the dev server shows an overlay.
    pub fn record_error(&self, error: &anyhow::Error) {
        let out = &self.project.out_dir;
        if let Ok(mut manifest) = Manifest::load(out) {
            manifest.error = Some(format!("{error:#}"));
            let _ = manifest.save(out);
        }
    }
}
