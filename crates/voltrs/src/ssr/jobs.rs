use super::*;

impl Worker {
    /// Runs `first` and every job taken while it waits on timers, until all of them have settled.
    /// Renders interleave on the one JavaScript event loop, so a Suspense boundary waiting on a slow
    /// promise does not hold the worker.
    pub(super) fn serve(&self, first: Job, jobs: &flume::Receiver<Job>, shared: &Shared) {
        self.context.with(|ctx| {
            let mut active = Vec::new();
            active.extend(self.start(&ctx, first));
            let tick = match ctx.globals().get::<_, Function>("__volt_tick") {
                Ok(tick) => tick,
                Err(error) => {
                    let message = describe(&ctx, error);
                    for job in active {
                        job.reply.finish(Err(message.clone()));
                    }
                    return;
                }
            };
            while !active.is_empty() {
                self.guarded(|| while ctx.execute_pending_job() {});
                if self.deliver(&ctx) {
                    continue;
                }
                active = self.settle(&ctx, active, shared.generation() != self.generation);
                if active.is_empty() {
                    break;
                }
                let wait = self.guarded(|| tick.call::<_, i32>(()));
                let wait = match wait {
                    Ok(0) => continue,
                    Ok(wait) => wait,
                    Err(error) => {
                        crate::log::js("error", &describe(&ctx, error));
                        continue;
                    }
                };
                if wait < 0 && self.fetching.get() == 0 {
                    let reason = "the render awaits a promise nothing resolves";
                    let mut asked = false;
                    for job in &mut active {
                        asked |= self.guarded(|| job.abort(reason));
                    }
                    if asked {
                        continue;
                    }
                    for job in active.drain(..) {
                        job.reply.finish(Err(format!("render never settled: {reason}")));
                    }
                    break;
                }
                let until_deadline = active
                    .iter()
                    .filter(|job| !job.reply.unbounded())
                    .map(|job| job.deadline.saturating_duration_since(Instant::now()))
                    .min()
                    .unwrap_or(RENDER_TIMEOUT);
                // Without timers the worker waits for a `fetch` response, at most until the earliest deadline.
                let timer = if wait < 0 { until_deadline } else { Duration::from_millis(wait as u64) };
                let timeout = timer.min(until_deadline).max(Duration::from_millis(1));
                let accepting = active.len() < MAX_ACTIVE && shared.generation() == self.generation;
                match self.wait(jobs, accepting, timeout) {
                    Wake::Job(job) => active.extend(self.start(&ctx, job)),
                    Wake::Fetched(fetched) => self.complete(&ctx, fetched),
                    Wake::Idle => {}
                }
            }
            self.run_due_timers(&ctx, &tick);
        });
    }

    /// Runs the timers already due once every render has settled. React schedules its last flush as a task
    /// after the render promise resolves; left queued, each one keeps its whole request alive, and the heap
    /// grows by one render tree per request until it hits the memory limit.
    pub(super) fn run_due_timers<'js>(&self, ctx: &Ctx<'js>, tick: &Function<'js>) {
        // One deadline covers the whole drain, so many slow callbacks cannot hold the worker past it.
        let deadline = Instant::now() + RENDER_TIMEOUT;
        self.set_deadline(Some(deadline));
        for _ in 0..MAX_IDLE_TIMERS {
            while ctx.execute_pending_job() {}
            if Instant::now() > deadline {
                break;
            }
            match tick.call::<_, i32>(()) {
                Ok(0) => {}
                Ok(_) => break,
                Err(error) => crate::log::js("error", &describe(ctx, error)),
            }
        }
        self.set_deadline(None);
    }

    /// Calls the job's function; a non-promise result or a synchronous error finishes it at once.
    pub(super) fn start<'js>(&self, ctx: &Ctx<'js>, job: Job) -> Option<Active<'js>> {
        let deadline = Instant::now() + RENDER_TIMEOUT;
        let mut sink = None;
        let called = self.guarded(|| -> rquickjs::Result<Value<'js>> {
            let volt: Object = ctx.globals().get("__VOLT__")?;
            let function: Function = volt.get(job.method)?;
            match &job.reply {
                Reply::Call(_) => function.call((job.payload.as_str(),)),
                Reply::Stream(channel) => {
                    let object = sink_object(ctx, channel)?;
                    sink = Some(object.clone());
                    function.call((job.payload.as_str(), object))
                }
            }
        });
        match called {
            Ok(value) => match value.as_promise() {
                Some(promise) => {
                    Some(Active { promise: promise.clone(), reply: job.reply, sink, deadline, aborted: false })
                }
                None => {
                    job.reply.finish(value.get::<String>().map_err(|e| describe(ctx, e)));
                    None
                }
            },
            Err(error) => {
                job.reply.finish(Err(describe(ctx, error)));
                None
            }
        }
    }

    /// Replies to settled jobs, aborts or fails timed-out ones and returns the ones still pending. An
    /// aborted render still completes its document, with the boundaries left pending rendered in the browser.
    pub(super) fn settle<'js>(&self, ctx: &Ctx<'js>, active: Vec<Active<'js>>, reloaded: bool) -> Vec<Active<'js>> {
        let mut pending = Vec::with_capacity(active.len());
        for mut job in active {
            match job.promise.state() {
                PromiseState::Pending if job.reply.unbounded() => {
                    if job.reply.detached() {
                        job.reply.finish(Err("the client went away".into()));
                    } else if reloaded {
                        job.reply.finish(Err("the server bundle was reloaded".into()));
                    } else {
                        pending.push(job);
                    }
                }
                PromiseState::Pending if Instant::now() > job.deadline => {
                    let reason = format!("render timed out after {}s", RENDER_TIMEOUT.as_secs());
                    if self.guarded(|| job.abort(&reason)) {
                        pending.push(job);
                    } else {
                        job.reply.finish(Err(reason));
                    }
                }
                PromiseState::Pending => pending.push(job),
                _ => {
                    let result = job.promise.result::<String>().unwrap_or(Err(rquickjs::Error::Exception));
                    job.reply.finish(result.map_err(|e| describe(ctx, e)));
                }
            }
        }
        pending
    }
}
