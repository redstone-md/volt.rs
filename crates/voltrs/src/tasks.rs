//! Application lifecycle: start-up hooks, background tasks tracked until shutdown, and stop hooks.

use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::sync::{Notify, watch};

use crate::context::State;
use crate::registry::BoxFuture;

/// How long shutdown waits for open requests and background tasks before exiting anyway.
pub(crate) const DRAIN_TIMEOUT: Duration = Duration::from_secs(10);

/// Counts running background tasks and tells them when the server is stopping.
pub(crate) struct Tasks {
    running: AtomicUsize,
    idle: Notify,
    stop: watch::Sender<bool>,
}

/// Decrements the running count when a task ends, also when it panics.
struct Running(Arc<Tasks>);

impl Drop for Running {
    fn drop(&mut self) {
        if self.0.running.fetch_sub(1, Ordering::AcqRel) == 1 {
            self.0.idle.notify_waiters();
        }
    }
}

impl Tasks {
    pub fn new() -> Arc<Self> {
        Arc::new(Self { running: AtomicUsize::new(0), idle: Notify::new(), stop: watch::channel(false).0 })
    }

    pub fn spawn<F>(self: &Arc<Self>, future: F) -> tokio::task::JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        self.running.fetch_add(1, Ordering::AcqRel);
        let running = Running(self.clone());
        tokio::spawn(async move {
            let _running = running;
            future.await
        })
    }

    pub fn stop(&self) {
        self.stop.send_replace(true);
    }

    pub fn is_stopping(&self) -> bool {
        *self.stop.borrow()
    }

    pub async fn stopping(&self) {
        let mut receiver = self.stop.subscribe();
        let _ = receiver.wait_for(|stopping| *stopping).await;
    }

    /// Resolves once no background task is running.
    pub async fn drained(&self) {
        loop {
            let notified = self.idle.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            if self.running.load(Ordering::Acquire) == 0 {
                return;
            }
            notified.await;
        }
    }
}

/// The running application as start-up hooks and background tasks see it.
#[derive(Clone)]
pub struct AppHandle {
    state: Arc<State>,
    tasks: Arc<Tasks>,
}

impl AppHandle {
    pub(crate) fn new(state: Arc<State>, tasks: Arc<Tasks>) -> Self {
        Self { state, tasks }
    }

    /// State registered with [`crate::App::state`]. Panics if it was not registered.
    pub fn state<T: Send + Sync + 'static>(&self) -> &T {
        self.try_state().unwrap_or_else(|| panic!("state `{}` is not registered", std::any::type_name::<T>()))
    }

    pub fn try_state<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.state.get()
    }

    /// Runs a future in the background; shutdown waits for it (up to 10 seconds).
    pub fn spawn<F>(&self, future: F) -> tokio::task::JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        self.tasks.spawn(future)
    }

    /// Resolves when the server starts shutting down: long-running tasks select on it to finish their
    /// current unit of work and return.
    pub async fn stopping(&self) {
        self.tasks.stopping().await;
    }

    pub fn is_stopping(&self) -> bool {
        self.tasks.is_stopping()
    }
}

pub(crate) type Hook<T> = Box<dyn FnOnce(AppHandle) -> BoxFuture<T> + Send>;

pub(crate) fn hook<T, F, Fut>(handler: F) -> Hook<T>
where
    F: FnOnce(AppHandle) -> Fut + Send + 'static,
    Fut: Future<Output = T> + Send + 'static,
{
    Box::new(move |app| Box::pin(handler(app)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn tasks_hear_the_stop_and_are_drained() {
        let tasks = Tasks::new();
        let app = AppHandle::new(Arc::new(State::default()), tasks.clone());
        let (done, mut finished) = tokio::sync::mpsc::unbounded_channel();
        for _ in 0..3 {
            let (app, done) = (app.clone(), done.clone());
            drop(app.clone().spawn(async move {
                app.stopping().await;
                tokio::time::sleep(Duration::from_millis(20)).await;
                done.send(()).unwrap();
            }));
        }
        let failed = app.spawn(async { panic!("a failing task still counts as finished") });
        assert!(tokio::time::timeout(Duration::from_millis(50), tasks.drained()).await.is_err());
        tasks.stop();
        assert!(app.is_stopping());
        tokio::time::timeout(Duration::from_secs(2), tasks.drained()).await.unwrap();
        assert!(failed.await.unwrap_err().is_panic());
        assert_eq!(app.spawn(async { 7 }).await.unwrap(), 7);
        drop(done);
        let mut count = 0;
        while finished.recv().await.is_some() {
            count += 1;
        }
        assert_eq!(count, 3);
    }
}
