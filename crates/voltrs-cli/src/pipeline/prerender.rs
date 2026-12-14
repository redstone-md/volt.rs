//! Route segment config, build-time paths and prerendering of pages and route handlers.

use anyhow::{Context, Result};
use serde_json::Value;
use voltrs::manifest::{Manifest, PrerenderedResponse, prerender_file};
use voltrs::router::{Params, RoutePattern};
use voltrs::sdk::ServerInfo;
use voltrs::ssr::{Engine, EngineOptions};

use super::Pipeline;
use crate::routes::Route;

/// Route exports read from the server bundle by `__VOLT__.routes()`.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct RouteConfig {
    id: String,
    revalidate: Option<u64>,
    dynamic: String,
    #[serde(default = "enabled")]
    dynamic_params: bool,
    #[serde(default)]
    static_params: bool,
    /// A Pages Router page with `getStaticProps`.
    #[serde(default, rename = "static")]
    is_static: bool,
}

fn enabled() -> bool {
    true
}

/// Route handler exports read from the server bundle by `__VOLT__.handlers()`.
#[derive(serde::Deserialize)]
struct HandlerConfig {
    id: String,
    methods: Vec<String>,
    dynamic: String,
}

/// Result of `__VOLT__.staticParams(id)`: `generateStaticParams` or `getStaticPaths` output.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct StaticParams {
    #[serde(default)]
    params: Vec<Value>,
    #[serde(default)]
    paths: Vec<String>,
    dynamic_params: Option<bool>,
}

impl StaticParams {
    /// Concrete URL paths for `pattern`, skipping entries that miss a param.
    fn resolve(self, pattern: &RoutePattern) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for value in &self.params {
            match Params::from_json(value).and_then(|params| pattern.href(&params)) {
                Some(path) => out.push(path),
                None => voltrs::log::warn(&format!("{}: ignored static params {value}", pattern.as_str())),
            }
        }
        for path in self.paths {
            if pattern.matches(&path).is_some() {
                out.push(path);
            } else {
                voltrs::log::warn(&format!("{}: static path `{path}` does not match the route", pattern.as_str()));
            }
        }
        let mut seen = std::collections::HashSet::new();
        out.retain(|path| seen.insert(path.clone()));
        out
    }
}

impl Pipeline<'_> {
    /// Reads route exports (`revalidate`, `dynamic`, `dynamicParams`) and build-time paths
    /// (`generateStaticParams`, `getStaticPaths`) from the built server bundle. Returns the route handlers
    /// whose `GET` response is built once (`dynamic = "force-static"`).
    pub(super) async fn apply_route_config(
        &self,
        manifest: &mut Manifest,
        routes: &[Route],
        info: &ServerInfo,
    ) -> Result<Vec<String>> {
        let engine = Engine::start(EngineOptions {
            bundle: self.project.out_dir.join(&manifest.server),
            size: voltrs::ssr::PoolSize::fixed(1),
            memory_limit: self.project.config.server.memory_limit_mb * 1024 * 1024,
            dev: false,
            fetch: voltrs::ssr::FetchOptions::from_config(&self.project.config.server),
            function_source: self.project.config.server.function_source,
        })
        .map_err(|e| anyhow::anyhow!("{}", e.message()))?;
        let output = engine.call("routes", String::new()).await.map_err(|e| anyhow::anyhow!("{}", e.message()))?;
        let configs: Vec<RouteConfig> = serde_json::from_str(&output).context("invalid route config")?;
        for config in configs {
            let Some(route) =
                routes.iter().find(|r| r.id == config.id).filter(|r| !r.is_special() && r.intercept.is_none())
            else {
                continue;
            };
            let Some(entry) = manifest.routes.iter_mut().find(|r| r.id == config.id) else {
                continue;
            };
            entry.dynamic_params = config.dynamic_params;
            entry.static_props = config.is_static;
            let loader = Self::has_loader(route, info);
            if config.is_static && loader {
                voltrs::log::warn(&format!(
                    "{} has getStaticProps and a Rust loader: it renders per request and is never cached",
                    config.id
                ));
            }
            // Like Next.js, `revalidate = 0` opts out of caching instead of expiring on every request.
            if config.dynamic == "force-dynamic" || config.revalidate == Some(0) {
                entry.dynamic = true;
                continue;
            }
            match config.dynamic.as_str() {
                "error" if loader => anyhow::bail!(
                    "{} exports dynamic = \"error\" but has a Rust loader, which reads the request; \
                     use \"force-static\" to cache its output anyway",
                    config.id
                ),
                "force-static" | "error" => {
                    entry.force_static = true;
                    entry.dynamic = false;
                }
                "auto" => {}
                other => {
                    voltrs::log::warn(&format!("{}: unknown `dynamic` value {other:?}, using \"auto\"", config.id))
                }
            }
            entry.revalidate = config.revalidate;
            if !route.is_dynamic() {
                entry.paths = vec![route.id.clone()];
                continue;
            }
            if !config.static_params {
                continue;
            }
            let output = engine
                .call("staticParams", route.id.clone())
                .await
                .map_err(|e| anyhow::anyhow!("generating static params of {}: {}", route.id, e.message()))?;
            let Some(params) = serde_json::from_str::<Option<StaticParams>>(&output)
                .with_context(|| format!("invalid static params of {}", route.id))?
            else {
                continue;
            };
            entry.dynamic_params &= params.dynamic_params.unwrap_or(true);
            entry.paths = params.resolve(&RoutePattern::parse(&route.id));
            entry.dynamic = loader && !entry.force_static;
        }
        let output = engine.call("handlers", String::new()).await.map_err(|e| anyhow::anyhow!("{}", e.message()))?;
        let handlers: Vec<HandlerConfig> = serde_json::from_str(&output).context("invalid route handler config")?;
        let mut prerender = Vec::new();
        for handler in handlers.into_iter().filter(|h| h.dynamic == "force-static" || h.dynamic == "error") {
            if !handler.methods.iter().any(|m| m == "GET") {
                voltrs::log::warn(&format!("{}: dynamic = \"{}\" without a GET handler", handler.id, handler.dynamic));
            } else if RoutePattern::parse(&handler.id).is_dynamic() {
                voltrs::log::warn(&format!("{}: only route handlers without params are prerendered", handler.id));
            } else {
                prerender.push(handler.id);
            }
        }
        Ok(prerender)
    }

    /// Runs the `GET` handler of each `force-static` route handler and writes its response to `prerender/`.
    pub(super) async fn prerender_handlers(&self, manifest: &mut Manifest, ids: &[String]) -> Result<()> {
        if ids.is_empty() {
            return Ok(());
        }
        let renderer = voltrs::App::new()
            .root(&self.project.root)
            .static_renderer()
            .map_err(|e| anyhow::anyhow!("{}", e.message()))?;
        for id in ids {
            let response = match renderer.handler(id).await {
                Ok(response) if response.status.is_success() => response,
                Ok(response) => {
                    voltrs::log::warn(&format!("skipped prerendering {id}: status {}", response.status));
                    continue;
                }
                Err(error) => anyhow::bail!("prerendering the route handler {id}: {}", error.message()),
            };
            let Some(file) = prerender_file(id, "body") else { continue };
            let path = self.project.out_dir.join(&file);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&path, &response.body)?;
            let headers = response
                .headers
                .iter()
                .filter_map(|(name, value)| Some((name.as_str().to_owned(), value.to_str().ok()?.to_owned())))
                .collect();
            if let Some(entry) = manifest.handlers.iter_mut().find(|h| &h.id == id) {
                entry.prerendered = Some(PrerenderedResponse { status: response.status.as_u16(), headers, file });
            }
        }
        voltrs::log::ready(&format!("prerendered {} route handlers", ids.len()));
        Ok(())
    }

    /// Renders every known path of routes without a Rust loader into `prerender/`, once per `[i18n]` locale.
    pub(super) async fn prerender(&self, manifest: &mut Manifest, info: &ServerInfo) -> Result<()> {
        let config = &self.project.config;
        let targets: Vec<String> = manifest
            .routes
            .iter()
            .filter(|r| r.is_page() && !r.dynamic && !info.loaders.contains(&r.id))
            .flat_map(|r| &r.paths)
            .flat_map(|path| config.i18n.variants(path).into_iter().map(|(_, localized)| localized))
            .collect();
        let dir = self.project.out_dir.join(voltrs::manifest::PRERENDER_DIR);
        crate::util::reset_dir(&dir)?;
        if targets.is_empty() {
            return Ok(());
        }
        let renderer = voltrs::App::new()
            .root(&self.project.root)
            .static_renderer()
            .map_err(|e| anyhow::anyhow!("{}", e.message()))?;
        let mut jobs = tokio::task::JoinSet::new();
        for path in targets {
            let renderer = renderer.clone();
            jobs.spawn(async move { renderer.page(&path).await });
        }
        let mut count = 0;
        while let Some(page) = jobs.join_next().await {
            let page = page?;
            if page.status != voltrs::StatusCode::OK {
                voltrs::log::warn(&format!("skipped prerendering {}: status {}", page.path, page.status));
                continue;
            }
            let (Some(html), Some(data)) = (prerender_file(&page.path, "html"), prerender_file(&page.path, "json"))
            else {
                voltrs::log::warn(&format!("skipped prerendering {}: unsafe file name", page.path));
                continue;
            };
            for (file, body) in [(html, &page.html), (data, &page.data)] {
                let path = self.project.out_dir.join(file);
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(&path, body)?;
            }
            let route_path = config.split_locale(&page.path).1;
            if let Some(entry) = manifest.routes.iter_mut().find(|r| r.paths.iter().any(|p| p == route_path)) {
                entry.revalidate = entry.revalidate.or(page.revalidate);
                entry.prerendered.push(page.path);
            }
            count += 1;
        }
        for entry in &mut manifest.routes {
            entry.prerendered.sort();
        }
        voltrs::log::ready(&format!("prerendered {count} pages"));
        Ok(())
    }
}
