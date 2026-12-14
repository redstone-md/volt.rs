//! Elastic sizing of the render pool: workers start when jobs wait in the queue and the extra ones exit
//! after a quiet period, so an idle server holds one QuickJS heap instead of one per core.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use super::{EngineOptions, Job, Shared, Worker};
use crate::error::{Error, Result};

/// How many workers the pool may run and how long an extra one waits for work before it exits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoolSize {
    /// Workers kept running when idle; at least one.
    pub min: usize,
    /// Upper bound under load; at least `min`.
    pub max: usize,
    pub idle: Duration,
}

impl PoolSize {
    /// A pool that never grows or shrinks.
    pub fn fixed(workers: usize) -> Self {
        let workers = workers.max(1);
        Self { min: workers, max: workers, idle: Duration::from_secs(3600) }
    }

    fn normalized(self) -> Self {
        let min = self.min.max(1);
        Self { min, max: self.max.max(min), idle: self.idle }
    }
}

/// Shared state of the workers: the queue, the bundle and the count of running workers.
pub(super) struct Pool {
    pub(super) jobs: flume::Receiver<Job>,
    pub(super) shared: Arc<Shared>,
    pub(super) options: EngineOptions,
    size: PoolSize,
    live: AtomicUsize,
    /// Set while a worker evaluates the bundle, so a burst starts workers one by one instead of all at once.
    starting: AtomicBool,
    spawned: AtomicUsize,
}

impl Pool {
    pub(super) fn new(jobs: flume::Receiver<Job>, shared: Arc<Shared>, options: EngineOptions) -> Arc<Self> {
        let size = options.size.normalized();
        Arc::new(Self {
            jobs,
            shared,
            options,
            size,
            live: AtomicUsize::new(0),
            starting: AtomicBool::new(false),
            spawned: AtomicUsize::new(0),
        })
    }

    /// Starts the minimum number of workers and waits until the first one has evaluated the bundle.
    pub(super) fn start(self: &Arc<Self>) -> Result<()> {
        let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Result<(), String>>();
        for _ in 0..self.size.min {
            self.live.fetch_add(1, Ordering::SeqCst);
            self.spawn(Some(ready_tx.clone()))?;
        }
        drop(ready_tx);
        match ready_rx.recv() {
            Ok(Ok(())) => Ok(()),
            Ok(Err(message)) => Err(Error::internal(message)),
            Err(_) => Err(Error::internal("SSR workers exited during startup")),
        }
    }

    /// Workers currently running or starting.
    pub(super) fn live(&self) -> usize {
        self.live.load(Ordering::SeqCst)
    }

    /// Starts one more worker when jobs wait in the queue, the pool is below its maximum and no other
    /// worker is starting.
    pub(super) fn grow(self: &Arc<Self>) {
        if self.jobs.is_empty() || self.live() >= self.size.max {
            return;
        }
        if self.starting.swap(true, Ordering::SeqCst) {
            return;
        }
        if !update(&self.live, |live| (live < self.size.max).then_some(live + 1)) {
            self.starting.store(false, Ordering::SeqCst);
            return;
        }
        if let Err(error) = self.spawn(None) {
            crate::log::js("error", &error.to_string());
            self.live.fetch_sub(1, Ordering::SeqCst);
            self.starting.store(false, Ordering::SeqCst);
        }
    }

    /// Called by a worker once its bundle is evaluated (or failed to evaluate): lets the next one start.
    pub(super) fn started(self: &Arc<Self>) {
        self.starting.store(false, Ordering::SeqCst);
        self.grow();
    }

    /// Whether a worker that waited `idle` without a job may exit: only while more than `min` run.
    pub(super) fn retire(&self) -> bool {
        update(&self.live, |live| (live > self.size.min).then_some(live - 1))
    }

    /// Accounts for a worker that stopped for another reason (its bundle failed, the queue closed).
    pub(super) fn exited(&self) {
        self.live.fetch_sub(1, Ordering::SeqCst);
    }

    pub(super) fn idle(&self) -> Duration {
        self.size.idle
    }

    fn spawn(self: &Arc<Self>, ready: Option<std::sync::mpsc::Sender<Result<(), String>>>) -> Result<()> {
        let index = self.spawned.fetch_add(1, Ordering::SeqCst);
        let pool = self.clone();
        thread::Builder::new()
            .name(format!("volt-ssr-{index}"))
            .stack_size(16 * 1024 * 1024)
            .spawn(move || Worker::run(pool, ready))
            .map(|_| ())
            .map_err(|e| Error::internal(format!("cannot spawn SSR worker: {e}")))
    }
}

/// Applies `change` to `counter` atomically; returns `false`, leaving it as it is, when `change` declines.
fn update(counter: &AtomicUsize, change: impl Fn(usize) -> Option<usize>) -> bool {
    let mut current = counter.load(Ordering::SeqCst);
    while let Some(next) = change(current) {
        match counter.compare_exchange_weak(current, next, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => return true,
            Err(actual) => current = actual,
        }
    }
    false
}

/// Hands the pages freed by an exited worker's heap back to the system, which glibc does not do on its own
/// for memory freed from a thread arena.
pub(super) fn release_memory() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: `malloc_trim` only walks the allocator's own free lists.
    unsafe {
        libc::malloc_trim(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ssr::{Engine, FetchOptions};

    const BUNDLE: &str = r#"
globalThis.__VOLT__ = {
  spin(ms) {
    const end = Date.now() + Number(ms);
    while (Date.now() < end) {}
    return ms;
  },
};
"#;

    #[tokio::test]
    async fn grows_under_queued_load_and_shrinks_when_idle() {
        let dir = std::env::temp_dir().join(format!("volt-pool-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bundle = dir.join("server.js");
        std::fs::write(&bundle, BUNDLE).unwrap();
        let size = PoolSize { min: 1, max: 3, idle: Duration::from_millis(200) };
        let fetch = FetchOptions::default();
        let options =
            EngineOptions { bundle, size, memory_limit: 32 * 1024 * 1024, dev: false, fetch, function_source: true };
        let engine = Engine::start(options).unwrap();
        assert_eq!(engine.workers(), 1);

        let calls: Vec<_> = (0..12)
            .map(|_| {
                let engine = engine.clone();
                tokio::spawn(async move { engine.call("spin", "100".into()).await })
            })
            .collect();
        for call in calls {
            assert_eq!(call.await.unwrap().unwrap(), "100");
        }
        assert_eq!(engine.workers(), 3, "the pool did not grow to its maximum");

        tokio::time::sleep(Duration::from_millis(700)).await;
        assert_eq!(engine.workers(), 1, "idle workers above the minimum did not exit");
    }
}
