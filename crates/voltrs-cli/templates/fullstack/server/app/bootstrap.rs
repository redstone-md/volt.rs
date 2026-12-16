use voltrs::{App, AppHandle, Error, Result, log};

use super::{Module, Services};
use crate::cache::Cache;
use crate::config::Config;
use crate::db::Database;
use crate::mail::Mailer;

/// Starts the server: connections first, so a wrong DATABASE_URL fails before the port opens.
pub struct Bootstrap {
    modules: Vec<Box<dyn Module>>,
}

impl Bootstrap {
    pub fn new(modules: Vec<Box<dyn Module>>) -> Self {
        Self { modules }
    }

    /// Blocking entry point for `fn main`.
    pub fn run(self) {
        // `volt build` runs the binary with --emit-sdk to write the TypeScript client; that needs no database.
        if std::env::args().any(|arg| arg == "--emit-sdk") {
            return App::new().run();
        }
        // The MongoDB driver brings a second TLS backend; use ring for the whole process, like voltrs does.
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let runtime = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
            Ok(runtime) => runtime,
            Err(error) => return fail(&format!("cannot start tokio: {error}")),
        };
        if let Err(error) = runtime.block_on(self.serve()) {
            fail(error.message());
        }
    }

    async fn serve(self) -> Result<()> {
        let config = Config::from_env()?;
        let db = Database::connect(&config.database_url).await?;
        db.prepare(&self.modules).await?;
        let cache = Cache::connect(config.redis_url.as_deref()).await?;
        let mailer = Mailer::new(&config)?;
        let names: Vec<&str> = self.modules.iter().map(|module| module.name()).collect();
        log::info(&format!(
            "modules: {}; database: {}, cache: {}, mail: {}",
            names.join(", "),
            db.kind(),
            cache.kind(),
            mailer.kind()
        ));
        let services = Services { config, db, cache, mailer };
        let mut app = App::new().state(services.clone()).on_start(require_secret);
        for module in &self.modules {
            app = module.register(app, &services);
        }
        app.serve().await
    }
}

/// Private cookies are encrypted with a key derived from `VOLT_SECRET`. `volt dev` falls back to a random key;
/// a production build would fail every sign-in without it, so it refuses to start instead.
async fn require_secret(_: AppHandle) -> Result<()> {
    let set = std::env::var("VOLT_SECRET").is_ok_and(|secret| secret.len() >= 32);
    if set || cfg!(debug_assertions) { Ok(()) } else { Err(Error::internal("set VOLT_SECRET to 32 or more bytes")) }
}

fn fail(message: &str) {
    log::error(message);
    std::process::exit(1);
}
