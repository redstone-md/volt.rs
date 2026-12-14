//! React rendering on a pool of QuickJS workers.

mod bytecode;
mod fetch;
mod host;
mod jobs;
mod pool;
mod worker;

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bytes::Bytes;
use rquickjs::{
    CaughtError, Context, Ctx, Function, Object, Promise, Runtime, TypedArray, Value, promise::PromiseState,
};
use tokio::sync::{mpsc, oneshot};

use crate::error::{Error, Result};

pub use fetch::{FetchOptions, FetchRequest, FetchResponse, Fetcher};
pub use pool::PoolSize;

use host::*;
use worker::*;

/// Joins the fragments of a builtin script into one function, so they share its scope.
macro_rules! builtin {
    ($($file:literal),+ $(,)?) => {
        concat!("(() => {\n", $(include_str!($file), "\n",)+ "})();\n")
    };
}

/// Web APIs React and fetch need on top of QuickJS.
const POLYFILLS: &str = builtin!(
    "polyfills/1-base.js",
    "polyfills/2-url.js",
    "polyfills/3-streams.js",
    "polyfills/4-blob.js",
    "polyfills/5-fetch.js",
);
/// Intl for QuickJS, which has none; see `scripts/intl-data.mjs` for its data.
const INTL: &str =
    builtin!("intl/1-locales.js", "intl/2-number.js", "intl/3-plural.js", "intl/4-date.js", "intl/5-text.js");
const INTL_DATA: &str = include_str!("intl-data.json");

const RENDER_TIMEOUT: Duration = Duration::from_secs(10);
/// How long an aborted render may take to flush its client-rendered boundaries before it is failed.
const ABORT_GRACE: Duration = Duration::from_secs(2);
/// Heap growth that triggers the first collection. 2 MB keeps a worker's heap near its live size: on the default
/// template it cut RSS under load from 71 to 59 MB at 256 connections with no measurable loss of throughput.
const GC_THRESHOLD: usize = 2 * 1024 * 1024;
/// Renders one worker interleaves while they wait on timers. It is kept small because all their work
/// after the timers runs on this one thread: further jobs stay in the shared queue for idler workers.
const MAX_ACTIVE: usize = 8;
/// Due timers a worker runs after its renders settle, so a timer that keeps rescheduling itself cannot hold it.
const MAX_IDLE_TIMERS: usize = 1024;

struct Job {
    method: &'static str,
    payload: String,
    reply: Reply,
}

/// Where the result of a job goes.
enum Reply {
    Call(oneshot::Sender<Result<String, String>>),
    Stream(Arc<Sink>),
}

impl Reply {
    fn finish(self, result: Result<String, String>) {
        match self {
            Self::Call(reply) => {
                let _ = reply.send(result);
            }
            Self::Stream(sink) => sink.close(result),
        }
    }

    /// Whether the job streams a response body past its deadline, see [`Engine::stream_response`].
    fn unbounded(&self) -> bool {
        matches!(self, Self::Stream(sink) if sink.open && sink.shell.load(Ordering::SeqCst))
    }

    /// Whether nobody reads the stream any more.
    fn detached(&self) -> bool {
        let Self::Stream(sink) = self else { return false };
        sink.events.lock().ok().is_none_or(|events| events.as_ref().is_none_or(|events| events.is_closed()))
    }
}

/// Output of a streamed render, in order: at most one shell, its chunks, then the end.
#[derive(Debug)]
pub enum StreamEvent {
    /// JSON sent once the shell is ready (status, route), before any chunk.
    Shell(String),
    Chunk(Bytes),
    /// The function's return value: empty after a streamed shell, else a complete buffered result.
    Done(Result<String, String>),
}

/// The channel a streaming render writes to. Writes fail once the receiver is gone or the job has ended,
/// which tells the JavaScript side to abort rendering. The render may set `sink.abort(reason)`, which the
/// worker calls when the render runs past its deadline or waits on a promise nothing can resolve.
struct Sink {
    events: Mutex<Option<mpsc::UnboundedSender<StreamEvent>>>,
    /// Request body handed to the function as `sink.body`, a `Uint8Array`.
    body: Bytes,
    /// Whether the body may keep streaming once the shell is out, as a route handler's response may.
    open: bool,
    /// Whether the shell went out.
    shell: AtomicBool,
}

impl Sink {
    fn send(&self, event: StreamEvent) -> bool {
        if matches!(event, StreamEvent::Shell(_)) {
            self.shell.store(true, Ordering::SeqCst);
        }
        match self.events.lock().ok().as_deref() {
            Some(Some(events)) => events.send(event).is_ok(),
            _ => false,
        }
    }

    fn close(&self, result: Result<String, String>) {
        if let Some(events) = self.events.lock().ok().and_then(|mut e| e.take()) {
            let _ = events.send(StreamEvent::Done(result));
        }
    }
}

/// Configuration of the rendering pool.
#[derive(Debug, Clone)]
pub struct EngineOptions {
    pub bundle: PathBuf,
    pub size: PoolSize,
    pub memory_limit: usize,
    pub dev: bool,
    /// What `fetch` in server code may reach.
    pub fetch: FetchOptions,
    /// Keeps function source in the bundle's bytecode for `Function.prototype.toString`.
    pub function_source: bool,
}

/// A pool of isolated QuickJS runtimes executing the server bundle.
#[derive(Clone)]
pub struct Engine {
    jobs: flume::Sender<Job>,
    pool: Arc<pool::Pool>,
}

/// Bundle location and its version, swapped by [`Engine::reload`].
struct Shared {
    generation: AtomicU64,
    bundle: std::sync::RwLock<PathBuf>,
    bytecode: bytecode::BytecodeCache,
}

impl Shared {
    fn bundle(&self) -> PathBuf {
        self.bundle.read().map(|b| b.clone()).unwrap_or_else(|p| p.into_inner().clone())
    }

    fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }
}

impl Engine {
    /// Starts the minimum number of workers and waits until the first one has evaluated the bundle.
    pub fn start(options: EngineOptions) -> Result<Self> {
        let (jobs, receiver) = flume::unbounded::<Job>();
        let shared = Arc::new(Shared {
            generation: AtomicU64::new(0),
            bundle: std::sync::RwLock::new(options.bundle.clone()),
            bytecode: bytecode::BytecodeCache::new(options.function_source),
        });
        let pool = pool::Pool::new(receiver, shared, options);
        pool.start()?;
        Ok(Self { jobs, pool })
    }

    /// Workers currently running or starting.
    pub fn workers(&self) -> usize {
        self.pool.live()
    }

    /// Calls `globalThis.__VOLT__[method](payload)` and returns its string result.
    pub async fn call(&self, method: &'static str, payload: String) -> Result<String> {
        let (reply, rx) = oneshot::channel();
        self.send(Job { method, payload, reply: Reply::Call(reply) })?;
        rx.await.map_err(|_| Error::internal("SSR worker dropped the request"))?.map_err(Error::internal)
    }

    /// Calls `globalThis.__VOLT__[method](payload, sink)`, where `sink.shell(json)` and `sink.write(bytes)`
    /// forward output as it is produced. Both return `false` once the receiver is dropped.
    pub fn stream(&self, method: &'static str, payload: String) -> Result<mpsc::UnboundedReceiver<StreamEvent>> {
        self.stream_with(method, payload, Bytes::new())
    }

    /// [`Engine::stream`] with binary input, passed to the function as `sink.body` (a `Uint8Array`).
    pub fn stream_with(
        &self,
        method: &'static str,
        payload: String,
        body: Bytes,
    ) -> Result<mpsc::UnboundedReceiver<StreamEvent>> {
        self.open_stream(method, payload, body, false)
    }

    /// [`Engine::stream_with`] for a response whose body may stream for as long as the client reads it, such as
    /// server-sent events: the render deadline covers the time to the shell only. The job ends when the function
    /// returns, when nobody reads the stream any more, or when the bundle is reloaded.
    pub fn stream_response(
        &self,
        method: &'static str,
        payload: String,
        body: Bytes,
    ) -> Result<mpsc::UnboundedReceiver<StreamEvent>> {
        self.open_stream(method, payload, body, true)
    }

    fn open_stream(
        &self,
        method: &'static str,
        payload: String,
        body: Bytes,
        open: bool,
    ) -> Result<mpsc::UnboundedReceiver<StreamEvent>> {
        let (events, rx) = mpsc::unbounded_channel();
        let sink = Arc::new(Sink { events: Mutex::new(Some(events)), body, open, shell: AtomicBool::new(false) });
        self.send(Job { method, payload, reply: Reply::Stream(sink) })?;
        Ok(rx)
    }

    fn send(&self, job: Job) -> Result<()> {
        self.jobs.send(job).map_err(|_| Error::internal("SSR pool is not running"))?;
        self.pool.grow();
        Ok(())
    }

    /// Makes every worker evaluate `bundle` before its next job.
    pub fn reload(&self, bundle: PathBuf) {
        if let Ok(mut current) = self.pool.shared.bundle.write() {
            *current = bundle;
        }
        self.pool.shared.generation.fetch_add(1, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests;
