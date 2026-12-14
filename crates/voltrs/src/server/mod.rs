//! Request dispatch: static assets, actions, data, API handlers and rendered pages.

use std::collections::{BTreeMap, HashMap};
use std::convert::Infallible;
use std::io::Write;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant, SystemTime};

use bytes::Bytes;
use http::{HeaderValue, Method, StatusCode, header};
use http_body_util::{BodyExt, Either, Full, Limited};
use hyper::body::Incoming;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::app::Prerendered;
use crate::assets::{StaticAssets, compressible, safe_join, serve_public};
use crate::cache::{self, CachedPage, Lookup, PageCache};
use crate::config::Config;
use crate::context::{Ctx, RequestParts, State};
use crate::dev::{EventStream, Hub};
use crate::document::{
    Document, ERROR_ROUTE, NOT_FOUND_ROUTE, PageState, RenderRequest, Site, SlotState, error_overlay,
};
use crate::error::{Error, ErrorKind, Result};
use crate::flash::ActionFlash;
use crate::form::FormData;
use crate::handlers::{self, Outcome, ScriptRequest, ScriptStream, collect, origin};
use crate::log;
use crate::manifest::{Manifest, RouteEntry, STATIC_PREFIX, SlotRoute};
use crate::matcher::{ConditionKind, PathMatcher, Verdict};
use crate::metadata::MetadataAssets;
use crate::registry::{self, ActionDef, ApiDef, BoxFuture, LoaderDef, Payload};
use crate::response::{IntoResponse, Response};
use crate::router::{Params, RoutePattern, Router, canonical_path};
use crate::seo::{self, MetadataRoute, Robots, SitemapEntry};
use crate::slots::Slots;
use crate::ssr::{Engine, EngineOptions, FetchOptions, FetchRequest, Fetcher, StreamEvent};
use crate::stream::PageStream;

mod actions;
mod build;
mod dispatch;
mod edge;
mod locale;
mod metadata;
mod page;
mod render;
mod resolve;
mod types;
mod util;

use build::Build;
pub(crate) use dispatch::serve;
use types::*;
use util::*;

/// Header of client navigations naming the route the client navigates from, which decides interceptions.
const FROM_HEADER: &str = "x-volt-from";

pub type Middleware = Arc<dyn Fn(Ctx) -> BoxFuture<Option<Response>> + Send + Sync>;
type HyperResponse = hyper::Response<Either<Full<Bytes>, Either<EventStream, Either<PageStream, ScriptStream>>>>;

pub(crate) struct Server {
    config: Arc<Config>,
    state: Arc<State>,
    middleware: Vec<Middleware>,
    build: RwLock<Arc<Build>>,
    engine: Engine,
    actions: HashMap<&'static str, &'static ActionDef>,
    loaders: HashMap<String, &'static LoaderDef>,
    apis: HashMap<Method, Router<&'static ApiDef>>,
    cache: Arc<PageCache>,
    hub: Option<Hub>,
    /// The error of the last `volt dev` rebuild when it failed; the previous build keeps serving meanwhile.
    failure: RwLock<Option<String>>,
    /// User agents that get complete documents instead of streams.
    bots: Option<regex::Regex>,
    #[cfg(feature = "images")]
    images: crate::images::Images,
    /// Proxies middleware rewrites to other origins.
    fetcher: Fetcher,
    dev: bool,
}

impl Server {
    pub fn new(config: Config, state: Arc<State>, middleware: Vec<Middleware>) -> Result<Arc<Self>> {
        let dev = crate::config::is_dev();
        let bots = config.server.bot_pattern().map_err(|e| Error::internal(e.0))?;
        let out_dir = config.out_dir();
        let build = Build::load(&out_dir)?;
        let engine = Engine::start(EngineOptions {
            bundle: out_dir.join(&build.manifest.server),
            size: config.pool_size(),
            memory_limit: config.server.memory_limit_mb * 1024 * 1024,
            dev,
            fetch: crate::ssr::FetchOptions::from_config(&config.server),
            function_source: config.server.function_source,
        })?;

        let mut actions = HashMap::new();
        for action in registry::actions() {
            if actions.insert(action.name, action).is_some() {
                return Err(Error::internal(format!("duplicate action `{}`", action.name)));
            }
        }
        let loaders = registry::loaders().map(|l| (RoutePattern::parse(l.route).as_str().to_owned(), l)).collect();
        let mut apis: HashMap<Method, Router<&'static ApiDef>> = HashMap::new();
        for api in registry::apis() {
            let method = Method::from_bytes(api.method.as_bytes()).unwrap_or(Method::GET);
            apis.entry(method).or_default().insert(api.path, api);
        }

        #[cfg(feature = "images")]
        let images = crate::images::Images::new(
            &config,
            &out_dir,
            match config.images.concurrency {
                0 => config.workers(),
                n => n,
            },
        )?;
        let server = Arc::new(Self {
            #[cfg(feature = "images")]
            images,
            cache: PageCache::shared(config.server.page_cache_mb * 1024 * 1024, config.i18n.clone()),
            fetcher: Fetcher::new(FetchOptions::from_config(&config.server)),
            hub: dev.then(Hub::default),
            failure: RwLock::new(build.manifest.error.clone().filter(|_| dev)),
            bots,
            config: Arc::new(config),
            state,
            middleware,
            build: RwLock::new(Arc::new(build)),
            engine,
            actions,
            loaders,
            apis,
            dev,
        });
        if !dev {
            server.cache.preload(&server.current().manifest.routes, &out_dir, &server.config);
        }
        Ok(server)
    }

    fn current(&self) -> Arc<Build> {
        self.build.read().map(|b| b.clone()).unwrap_or_else(|p| p.into_inner().clone())
    }

    /// Polls the manifest in development and hot-swaps the build when it changes.
    pub fn watch(self: &Arc<Self>) {
        let server = self.clone();
        let path = self.config.out_dir().join(crate::manifest::MANIFEST_FILE);
        std::thread::spawn(move || {
            let modified = |p: &PathBuf| std::fs::metadata(p).and_then(|m| m.modified()).ok();
            let mut last: Option<SystemTime> = modified(&path);
            loop {
                std::thread::sleep(Duration::from_millis(150));
                let now = modified(&path);
                if now == last {
                    continue;
                }
                last = now;
                let out_dir = server.config.out_dir();
                match Build::load(&out_dir) {
                    Ok(build) => {
                        let (event, data) = crate::dev::event(&server.current().manifest, &build.manifest);
                        if let Ok(mut failure) = server.failure.write() {
                            failure.clone_from(&build.manifest.error);
                        }
                        // A failed rebuild leaves partial static files behind: the open pages keep loading
                        // modules from the previous build, which stays in memory.
                        if build.manifest.error.is_none() {
                            let bundle = out_dir.join(&build.manifest.server);
                            if let Ok(mut slot) = server.build.write() {
                                *slot = Arc::new(build);
                            }
                            server.engine.reload(bundle);
                        }
                        if let Some(hub) = &server.hub {
                            hub.broadcast(event, &data);
                        }
                    }
                    Err(error) => log::error(error.message()),
                }
            }
        });
    }
}
