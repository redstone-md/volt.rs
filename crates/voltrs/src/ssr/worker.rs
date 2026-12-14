use super::*;

/// A job whose function returned a pending promise.
pub(super) struct Active<'js> {
    pub(super) promise: Promise<'js>,
    pub(super) reply: Reply,
    /// The sink object of a streaming job, whose `abort` ends the render early.
    pub(super) sink: Option<Object<'js>>,
    pub(super) deadline: Instant,
    pub(super) aborted: bool,
}

impl Active<'_> {
    /// Asks the render to finish now; returns `false` when it cannot be asked (no `abort`, or asked already).
    pub(super) fn abort(&mut self, reason: &str) -> bool {
        if self.aborted {
            return false;
        }
        let Some(abort) = self.sink.as_ref().and_then(|sink| sink.get::<_, Function>("abort").ok()) else {
            return false;
        };
        self.aborted = true;
        self.deadline = Instant::now() + ABORT_GRACE;
        if let Err(error) = abort.call::<_, ()>((reason,)) {
            crate::log::js("error", &describe(abort.ctx(), error));
        }
        true
    }
}

/// A finished `fetch`, delivered to `__volt_fetched` by the worker that started it.
pub(super) struct Fetched {
    pub(super) id: u32,
    pub(super) result: Result<(FetchResponse, Bytes), String>,
}

/// What a waiting worker woke up for.
pub(super) enum Wake {
    Job(Job),
    Fetched(Fetched),
    Idle,
}

pub(super) struct Worker {
    /// Owns the QuickJS heap the context lives in.
    pub(super) _runtime: Runtime,
    pub(super) context: Context,
    pub(super) generation: u64,
    pub(super) deadline: Arc<Mutex<Option<Instant>>>,
    pub(super) fetched: flume::Receiver<Fetched>,
    /// Requests started by `fetch` whose response has not been delivered yet.
    pub(super) fetching: Rc<Cell<usize>>,
}

impl Worker {
    /// Serves jobs until the queue closes or, past the pool's minimum, no job came for its idle time.
    pub(super) fn run(pool: Arc<pool::Pool>, ready: Option<std::sync::mpsc::Sender<Result<(), String>>>) {
        let (options, jobs, shared) = (&pool.options, &pool.jobs, &pool.shared);
        let loaded = Self::load(options, shared, shared.generation());
        match (&loaded, ready) {
            (_, Some(ready)) => {
                let _ = ready.send(loaded.as_ref().map(|_| ()).map_err(Clone::clone));
            }
            (Err(message), None) => crate::log::js("error", message),
            (Ok(_), None) => {}
        }
        pool.started();
        let Ok(mut worker) = loaded else {
            pool.exited();
            return;
        };
        loop {
            let job = match jobs.recv_timeout(pool.idle()) {
                Ok(job) => job,
                Err(flume::RecvTimeoutError::Timeout) if pool.retire() => break,
                Err(flume::RecvTimeoutError::Timeout) => continue,
                Err(flume::RecvTimeoutError::Disconnected) => {
                    pool.exited();
                    return;
                }
            };
            let current = shared.generation();
            if current != worker.generation {
                match Self::load(options, shared, current) {
                    Ok(fresh) => worker = fresh,
                    Err(message) => {
                        job.reply.finish(Err(message));
                        continue;
                    }
                }
            }
            worker.serve(job, jobs, shared);
        }
        drop(worker);
        pool::release_memory();
    }

    pub(super) fn load(options: &EngineOptions, shared: &Shared, generation: u64) -> Result<Self, String> {
        let bundle = shared.bundle();
        let runtime = Runtime::new().map_err(|e| e.to_string())?;
        runtime.set_memory_limit(options.memory_limit);
        runtime.set_gc_threshold(GC_THRESHOLD);
        runtime.set_max_stack_size(8 * 1024 * 1024);
        let deadline: Arc<Mutex<Option<Instant>>> = Arc::default();
        let watched = deadline.clone();
        runtime.set_interrupt_handler(Some(Box::new(move || {
            watched.lock().ok().and_then(|d| *d).is_some_and(|d| Instant::now() > d)
        })));
        let context = Context::full(&runtime).map_err(|e| e.to_string())?;
        let env = if options.dev { "development" } else { "production" };
        let (done, fetched) = flume::unbounded();
        let fetching = Rc::new(Cell::new(0));
        let client = FetchClient { fetcher: Fetcher::new(options.fetch.clone()), done, fetching: fetching.clone() };
        context.with(|ctx| -> Result<(), String> {
            install_host(&ctx, env, client).map_err(|e| describe(&ctx, e))?;
            bytecode::run_builtin(&ctx, "polyfills.js", POLYFILLS).map_err(|e| describe(&ctx, e))?;
            bytecode::run_builtin(&ctx, "intl.js", INTL).map_err(|e| describe(&ctx, e))?;
            let compiled = shared.bytecode.get_or_compile(&ctx, generation, &bundle);
            let bytes = compiled.map_err(|error| match error {
                bytecode::CompileError::Read(message) => message,
                bytecode::CompileError::Js(error) => describe(&ctx, error),
            })?;
            bytecode::run(&ctx, &bytes).map_err(|e| describe(&ctx, e))
        })?;
        Ok(Self { _runtime: runtime, context, generation, deadline, fetched, fetching })
    }

    /// Resolves the promise of a finished `fetch` through `__volt_fetched(id, head, body, error)`.
    pub(super) fn complete<'js>(&self, ctx: &Ctx<'js>, fetched: Fetched) {
        self.fetching.set(self.fetching.get().saturating_sub(1));
        let delivered = self.guarded(|| -> rquickjs::Result<()> {
            let callback: Function = ctx.globals().get("__volt_fetched")?;
            let null = Value::new_null(ctx.clone());
            match fetched.result {
                Ok((head, body)) => {
                    let head = serde_json::to_string(&head).unwrap_or_default();
                    let body = TypedArray::<u8>::new(ctx.clone(), body.to_vec())?;
                    callback.call((fetched.id, head, body, null))
                }
                Err(message) => callback.call((fetched.id, null.clone(), null, message)),
            }
        });
        if let Err(error) = delivered {
            crate::log::js("error", &describe(ctx, error));
        }
    }

    /// Delivers every `fetch` that has finished; returns whether there was one.
    pub(super) fn deliver<'js>(&self, ctx: &Ctx<'js>) -> bool {
        let mut any = false;
        while let Ok(fetched) = self.fetched.try_recv() {
            self.complete(ctx, fetched);
            any = true;
        }
        any
    }

    /// Waits up to `timeout` for a finished `fetch` or, when `accepting`, a new job.
    pub(super) fn wait(&self, jobs: &flume::Receiver<Job>, accepting: bool, timeout: Duration) -> Wake {
        if !accepting {
            return self.fetched.recv_timeout(timeout).map_or(Wake::Idle, Wake::Fetched);
        }
        flume::Selector::new()
            .recv(jobs, |job| job.map_or(Wake::Idle, Wake::Job))
            .recv(&self.fetched, |fetched| fetched.map_or(Wake::Idle, Wake::Fetched))
            .wait_timeout(timeout)
            .unwrap_or(Wake::Idle)
    }

    /// Runs JavaScript under the watchdog, which interrupts code that runs too long without yielding.
    pub(super) fn guarded<T>(&self, run: impl FnOnce() -> T) -> T {
        self.set_deadline(Some(Instant::now() + RENDER_TIMEOUT));
        let result = run();
        self.set_deadline(None);
        result
    }

    pub(super) fn set_deadline(&self, value: Option<Instant>) {
        if let Ok(mut deadline) = self.deadline.lock() {
            *deadline = value;
        }
    }
}
