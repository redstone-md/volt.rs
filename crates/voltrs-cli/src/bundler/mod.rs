//! Client and server bundles built with rolldown.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result, anyhow};
use arcstr::ArcStr;
use oxc_allocator::Allocator;
use oxc_ast::ast::Statement;
use oxc_parser::Parser;
use oxc_span::SourceType;
use rolldown::plugin::{
    HookBuildEndArgs, HookLoadArgs, HookLoadOutput, HookLoadReturn, HookNoopReturn, HookResolveIdArgs,
    HookResolveIdOutput, HookResolveIdReturn, HookTransformArgs, HookTransformOutput, HookTransformReturn, HookUsage,
    Plugin, PluginContext, SharedLoadPluginContext, SharedTransformPluginContext,
};
use rolldown::{
    Bundler, BundlerOptions, InputItem, OutputFormat, Platform, RawMinifyOptions, ResolveOptions, SourceMapType,
};
use rolldown_common::side_effects::HookSideEffects;
use rolldown_common::{ModuleType, Output};
use string_wizard::{MagicString, SourceMapOptions};

use crate::css::Stylesheet;
use crate::fonts::{FONT_MODULE, Fonts};
use crate::media::Media;
use crate::middleware::Middleware;
use crate::project::Project;
use crate::routes::{Handler, Kind, Module, Route, Segment, Slot};
use crate::styles::{ClassPart, CssModule, Styles};
use crate::util::{hash, to_slash};

mod generated;
mod options;
mod plugin;
mod routes;
mod rsc;

use generated::*;
pub use plugin::is_script;
use plugin::*;
pub use rsc::RscBuild;
use rsc::*;

const CLIENT_ENTRY: &str = "volt:client";
const SERVER_ENTRY: &str = "volt:server";
/// Installs the Fast Refresh runtime before React DOM loads; development client builds only.
const REFRESH_ENTRY: &str = "volt:refresh";
const MEDIA: [&str; 13] =
    ["png", "jpg", "jpeg", "gif", "webp", "avif", "svg", "ico", "woff", "woff2", "ttf", "otf", "mp4"];
const SCRIPTS: [&str; 8] = ["js", "jsx", "ts", "tsx", "mjs", "cjs", "mts", "cts"];

/// Next.js import paths served by the volt runtime.
const COMPAT: [(&str, &str); 20] = [
    ("next/link", "volt-rs/link"),
    ("next/navigation", "volt-rs/navigation"),
    ("next/router", "volt-rs/router"),
    ("next/document", "volt-rs/document"),
    ("next/app", "volt-rs/app"),
    ("next/image", "volt-rs/image"),
    ("next/script", "volt-rs/script"),
    ("next/head", "volt-rs/head"),
    ("next/form", "volt-rs/form"),
    ("next/dynamic", "volt-rs/dynamic"),
    ("next/cache", "volt-rs/cache"),
    ("next/web-vitals", "volt-rs/web-vitals"),
    ("next/server", "volt-rs/server"),
    ("next/headers", "volt-rs/headers"),
    ("node:async_hooks", "volt-rs/async-hooks"),
    ("async_hooks", "volt-rs/async-hooks"),
    ("next/og", "volt-rs/og"),
    ("next/font/google", "volt-rs/font/google"),
    ("next/font/local", "volt-rs/font/local"),
    ("next", "volt-rs"),
];

pub struct ServerBundle {
    pub file: String,
    pub css: Vec<Stylesheet>,
    /// Font files to preload on every page: those declared by the root layout and its imports.
    pub fonts: Vec<String>,
}

pub struct ClientBundle {
    pub entry: String,
    pub preload: Vec<String>,
    pub routes: HashMap<String, Vec<String>>,
    /// Every file of a development build, one per module, compared across rebuilds by `volt dev`.
    pub modules: Vec<ClientModule>,
}

/// A file of a development client build.
#[derive(Clone)]
pub struct ClientModule {
    pub url: String,
    /// Content hash of the code, or of the sources for installed packages: their output also varies with what
    /// the app uses of them and with rolldown's interop details, which the loaded instances do not depend on.
    pub digest: String,
    /// Whether it holds an app module instrumented for Fast Refresh.
    pub refresh: bool,
    /// URLs of the files it imports, statically or dynamically.
    pub imports: Vec<String>,
}

pub struct Bundle<'a> {
    project: &'a Project,
    routes: &'a [Route],
    /// Pages Router document, imported by the server bundle only.
    document: Option<Module>,
    /// `app/sitemap.ts`, `app/robots.ts` and `app/manifest.ts`, imported by the server bundle only.
    metadata_routes: Vec<(voltrs::seo::MetadataRoute, PathBuf)>,
    /// Route handlers and middleware, imported by the server bundle only.
    handlers: Vec<Handler>,
    middleware: Option<Middleware>,
    /// `instrumentation.ts` at the project root or in `src/`, imported by the server bundle only.
    instrumentation: Option<PathBuf>,
    dev: bool,
    assets: Assets,
    /// The Server Components build, with `[build] rsc = true`, which the other builds depend on.
    rsc: Option<RscBuild>,
}

/// What the bundles share with the CSS and font steps of the same build.
pub struct Assets {
    pub media: Media,
    pub styles: Arc<Styles>,
    pub fonts: Arc<Fonts>,
}

impl<'a> Bundle<'a> {
    pub fn new(project: &'a Project, routes: &'a [Route], dev: bool, assets: Assets) -> Result<Self> {
        let document = crate::routes::document(project.pages_dir.as_deref());
        let metadata_routes = crate::metadata::routes(project.app_dir.as_deref())?;
        let handlers = crate::routes::handlers(project.app_dir.as_deref(), routes)?;
        let middleware = Middleware::find(&project.root)?;
        let instrumentation =
            ["", "src"].iter().find_map(|dir| crate::routes::find_file(&project.root.join(dir), "instrumentation"));
        Ok(Self {
            project,
            routes,
            document,
            metadata_routes,
            handlers,
            middleware,
            instrumentation,
            dev,
            assets,
            rsc: None,
        })
    }

    pub fn handlers(&self) -> &[Handler] {
        &self.handlers
    }

    pub fn middleware(&self) -> Option<&Middleware> {
        self.middleware.as_ref()
    }

    async fn run(&self, options: BundlerOptions, shared: Arc<Shared>, write: bool) -> Result<Vec<Output>> {
        let plugin = rolldown::plugin::__inner::Pluginable::new_shared(VoltPlugin(shared.clone()));
        let mut bundler =
            Bundler::with_plugins(options, vec![plugin]).map_err(|e| anyhow!(crate::util::diagnostics(&e)))?;
        let output = if write { bundler.write().await } else { bundler.generate().await };
        let output = output.map_err(|e| anyhow!(shared.explain(crate::util::diagnostics(&e))))?;
        let unresolved: Vec<String> = output
            .warnings
            .iter()
            .filter(|w| matches!(w.kind(), rolldown_error::EventKind::UnresolvedImport))
            .map(|w| w.to_diagnostic().to_string())
            .collect();
        if !unresolved.is_empty() {
            return Err(anyhow!("{}", unresolved.join("\n")));
        }
        for warning in output.warnings.iter().filter(|w| !crate::util::is_noise(w)) {
            voltrs::log::warn(&warning.to_diagnostic().to_string());
        }
        Ok(output.assets)
    }

    /// Builds the server bundle evaluated by QuickJS. Also reports CSS in execution order.
    pub async fn server(&self) -> Result<ServerBundle> {
        let shared = self.shared(false);
        let assets = self.run(self.options(SERVER_ENTRY, false), shared.clone(), false).await?;
        let chunk = assets
            .iter()
            .find_map(|a| match a {
                Output::Chunk(chunk) => Some(chunk),
                Output::Asset(_) => None,
            })
            .context("server bundle produced no chunk")?;
        // The Server Components bundle runs first: the server bundle reads the routes it installs.
        let code = match &self.rsc {
            Some(rsc) => format!("{}\n{}", rsc.code, chunk.code),
            None => chunk.code.to_string(),
        };
        let dir = self.project.server_dir();
        crate::util::reset_dir(&dir)?;
        let file = format!("server-{}.js", hash(code.as_bytes()));
        std::fs::write(dir.join(&file), &code)?;

        let mut css: Vec<(String, Stylesheet)> = self.rsc.as_ref().map(|r| r.css.clone()).unwrap_or_default();
        for (id, sheet) in ordered_css(&shared) {
            if !css.iter().any(|(seen, _)| *seen == id) {
                css.push((id, sheet));
            }
        }
        let css = css.into_iter().map(|(_, sheet)| sheet).collect();
        let mut fonts = shared.preload_fonts.lock().map(|f| f.clone()).unwrap_or_default();
        if let Some(rsc) = self.rsc.as_ref().filter(|r| !r.fonts.is_empty()) {
            fonts = rsc.fonts.clone();
        }
        Ok(ServerBundle { file: format!("server/{file}"), css, fonts })
    }

    /// Builds the browser bundle with one lazy chunk per route.
    pub async fn client(&self) -> Result<ClientBundle> {
        crate::util::reset_dir(&self.project.static_dir().join("js"))?;
        let shared = self.shared(true);
        let assets = self.run(self.options(CLIENT_ENTRY, true), shared.clone(), true).await?;
        let chunks: HashMap<&str, &rolldown_common::OutputChunk> = assets
            .iter()
            .filter_map(|a| match a {
                Output::Chunk(chunk) => Some((chunk.filename.as_str(), chunk.as_ref())),
                Output::Asset(_) => None,
            })
            .collect();
        let prefix = self.project.config.static_prefix();
        let url = |file: &str| format!("{prefix}js/{file}");
        let closure = |start: &str| -> Vec<String> {
            let mut seen = HashSet::new();
            let mut stack = vec![start.to_owned()];
            let mut order = Vec::new();
            while let Some(file) = stack.pop() {
                if !seen.insert(file.clone()) {
                    continue;
                }
                order.push(file.clone());
                if let Some(chunk) = chunks.get(file.as_str()) {
                    stack.extend(chunk.imports.iter().map(ToString::to_string));
                }
            }
            order
        };
        let facade = |chunk: &rolldown_common::OutputChunk| chunk.facade_module_id.as_ref().map(|id| id.to_string());
        let entry_chunk = chunks
            .values()
            .find(|c| c.is_entry && facade(c).as_deref() == Some(format!("\0{CLIENT_ENTRY}").as_str()))
            .context("client bundle has no entry chunk")?;
        let entry_files = closure(&entry_chunk.filename);
        let entry_set: HashSet<&String> = entry_files.iter().collect();
        let mut routes = HashMap::new();
        for (index, route) in self.routes.iter().enumerate() {
            let key = format!("\0{}", self.route_key(index));
            if let Some(chunk) = chunks.values().find(|c| facade(c).as_deref() == Some(key.as_str())) {
                let files: Vec<String> =
                    closure(&chunk.filename).into_iter().filter(|f| !entry_set.contains(f)).map(|f| url(&f)).collect();
                routes.insert(route.id.clone(), files);
            }
        }
        let refreshed = shared.refreshed.lock().map(|r| r.clone()).unwrap_or_default();
        let modules = chunks
            .values()
            .filter(|_| self.dev)
            .map(|chunk| {
                let ids: Vec<&str> = chunk.module_ids.iter().map(|id| id.as_str()).collect();
                let dependency = !ids.is_empty() && ids.iter().all(|id| crate::refresh::is_dependency(id));
                let digest = if dependency {
                    hash(
                        &ids.iter()
                            .flat_map(|id| std::fs::read(strip_query(id)).unwrap_or_default())
                            .collect::<Vec<_>>(),
                    )
                } else {
                    hash(chunk.code.as_bytes())
                };
                ClientModule {
                    url: url(&chunk.filename),
                    digest,
                    refresh: matches!(ids.as_slice(), [id] if refreshed.contains(*id)),
                    imports: chunk.imports.iter().chain(&chunk.dynamic_imports).map(|file| url(file)).collect(),
                }
            })
            .collect();
        Ok(ClientBundle {
            entry: url(&entry_chunk.filename),
            preload: entry_files.iter().skip(1).map(|f| url(f)).collect(),
            routes,
            modules,
        })
    }
}
