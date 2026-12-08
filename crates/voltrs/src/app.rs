use std::future::Future;
use std::path::PathBuf;
use std::sync::Arc;

use bytes::Bytes;
use http::StatusCode;

use crate::config::Config;
use crate::context::{Ctx, State};
use crate::error::{Error, Result};
use crate::response::Response;
use crate::sdk::Sdk;
use crate::server::{self, Middleware, Server};
use crate::tasks::{AppHandle, DRAIN_TIMEOUT, Hook, Tasks, hook};
use crate::{config, log};

/// The application: state, middleware and the server entry point.
pub struct App {
    root: PathBuf,
    state: State,
    middleware: Vec<Middleware>,
    secret: Option<Vec<u8>>,
    starts: Vec<Hook<Result<()>>>,
    tasks: Vec<Hook<()>>,
    stops: Vec<Hook<()>>,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    pub fn new() -> Self {
        let root = std::env::var_os("VOLT_ROOT")
            .map(PathBuf::from)
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."));
        Self {
            root,
            state: State::default(),
            middleware: Vec::new(),
            secret: None,
            starts: Vec::new(),
            tasks: Vec::new(),
            stops: Vec::new(),
        }
    }

    /// Project directory containing `volt.toml` and `.volt/`.
    pub fn root(mut self, root: impl Into<PathBuf>) -> Self {
        self.root = root.into();
        self
    }

    /// Registers shared state, available through [`Ctx::state`].
    pub fn state<T: Send + Sync + 'static>(mut self, value: T) -> Self {
        self.state.insert(value);
        self
    }

    /// Secret (at least 32 bytes) for signed and private cookies, instead of the `VOLT_SECRET` variable.
    pub fn secret(mut self, secret: impl AsRef<[u8]>) -> Self {
        self.secret = Some(secret.as_ref().to_vec());
        self
    }

    fn install_secret(&self) -> Result<()> {
        match &self.secret {
            Some(secret) => crate::keys::install(secret),
            None => Ok(()),
        }
    }

    /// Runs once before the server accepts requests, in registration order (migrations, warm-ups).
    /// An error stops the start: the process exits with it.
    pub fn on_start<F, Fut>(mut self, handler: F) -> Self
    where
        F: FnOnce(AppHandle) -> Fut + Send + 'static,
        Fut: Future<Output = Result<()>> + Send + 'static,
    {
        self.starts.push(hook(handler));
        self
    }

    /// Starts a background task once the server listens. Shutdown signals it through
    /// [`AppHandle::stopping`] and waits for it to return (up to 10 seconds).
    pub fn task<F, Fut>(mut self, handler: F) -> Self
    where
        F: FnOnce(AppHandle) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        self.tasks.push(hook(handler));
        self
    }

    /// Runs once after open requests and background tasks have finished, before the process exits.
    pub fn on_stop<F, Fut>(mut self, handler: F) -> Self
    where
        F: FnOnce(AppHandle) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        self.stops.push(hook(handler));
        self
    }

    /// Runs before routing. Returning `Some` short-circuits the request.
    pub fn middleware<F, Fut>(mut self, handler: F) -> Self
    where
        F: Fn(Ctx) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Option<Response>> + Send + 'static,
    {
        self.middleware.push(std::sync::Arc::new(move |ctx| Box::pin(handler(ctx))));
        self
    }

    /// Blocking entry point for `fn main`. Also answers `--emit-sdk <dir>` for the CLI.
    pub fn run(self) {
        let args: Vec<String> = std::env::args().collect();
        if let Some(index) = args.iter().position(|a| a == "--emit-sdk") {
            let dir =
                args.get(index + 1).map(PathBuf::from).unwrap_or_else(|| self.root.join(config::OUT_DIR).join("types"));
            if let Err(error) = Sdk::generate().write(&dir) {
                log::error(&format!("cannot write SDK: {error}"));
                std::process::exit(1);
            }
            return;
        }
        let runtime = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
            Ok(runtime) => runtime,
            Err(error) => {
                log::error(&format!("cannot start tokio: {error}"));
                std::process::exit(1);
            }
        };
        if let Err(error) = runtime.block_on(self.serve()) {
            log::error(error.message());
            std::process::exit(1);
        }
    }

    /// Binds the configured address and serves until SIGINT or SIGTERM.
    pub async fn serve(mut self) -> Result<()> {
        self.install_secret()?;
        let config = Config::load(&self.root)?;
        let address = format!("{}:{}", config.server.host, config.server.port);
        let port = config.server.port;
        let tasks = Tasks::new();
        let mut state = std::mem::take(&mut self.state);
        state.insert(tasks.clone());
        let state = Arc::new(state);
        let app = AppHandle::new(state.clone(), tasks.clone());
        for start in self.starts.drain(..) {
            start(app.clone()).await?;
        }
        let server = Server::new(config, state, self.middleware)?;
        if config::is_dev() {
            server.watch();
        }
        let listener = tokio::net::TcpListener::bind(&address)
            .await
            .map_err(|e| Error::internal(format!("cannot bind {address}: {e}")))?;
        log::ready(&format!("ready on http://localhost:{port}"));
        for task in self.tasks {
            tasks.spawn(task(app.clone()));
        }
        server::serve(server, listener, tasks).await.map_err(Error::from)?;
        for stop in self.stops {
            if tokio::time::timeout(DRAIN_TIMEOUT, stop(app.clone())).await.is_err() {
                log::warn("a stop hook did not finish within 10 seconds");
            }
        }
        Ok(())
    }

    /// Loads the build without binding a listener, to render pages ahead of time.
    pub fn static_renderer(self) -> Result<StaticRenderer> {
        self.install_secret()?;
        let config = Config::load(&self.root)?;
        let mut state = self.state;
        state.insert(Tasks::new());
        Ok(StaticRenderer { server: Server::new(config, Arc::new(state), self.middleware)? })
    }
}

/// A page rendered ahead of time.
#[derive(Debug, Clone)]
pub struct Prerendered {
    /// Concrete app path, e.g. `/blog/hello`.
    pub path: String,
    pub status: StatusCode,
    pub html: String,
    /// Route data as served by `/_volt/data`, for client navigation on static hosts.
    pub data: String,
    /// `revalidate` seconds returned by `getStaticProps`.
    pub revalidate: Option<u64>,
}

/// Renders pages and generated files of the current build; used by `volt build` and `volt export`.
#[derive(Clone)]
pub struct StaticRenderer {
    server: Arc<Server>,
}

impl StaticRenderer {
    pub async fn page(&self, path: &str) -> Prerendered {
        self.server.prerender(path).await
    }

    /// The `GET` response of the route handler `id`, a static pattern such as `/feed.xml`.
    pub async fn handler(&self, id: &str) -> Result<Response> {
        self.server.prerender_handler(id).await
    }

    pub async fn not_found(&self) -> Prerendered {
        self.server.prerender_not_found().await
    }

    /// `robots.txt`, `sitemap.xml` and `llms.txt` as `(file name, body)`.
    pub async fn files(&self) -> Vec<(String, Bytes)> {
        self.server.generated_files().await
    }
}
