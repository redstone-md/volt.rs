// Async context for the server bundle: the store of each `AsyncLocalStorage`, carried across `await`, `.then`
// callbacks and timers. QuickJS has no hook around an `await` continuation, so `volt build` rewrites every
// `await x` of app code and of this runtime into `resume(snapshot(), await settle(x))`.

/**
 * `current`: stores of the running code, a frozen `Map` from storage to store, replaced on every change. Kept on
 * `globalThis` so that the Server Components bundle of `[build] rsc = true`, evaluated beside the server bundle
 * with its own copy of this module, shares the context.
 */
const shared = (globalThis.__VOLT_CONTEXT__ ??= { current: undefined, installed: false });

/** A rejection carried through `await` as a value, so that `resume` can restore the context before rethrowing. */
class Failure {
  constructor(error) {
    this.error = error;
  }
}

const fail = (error) => new Failure(error);
const then = Promise.prototype.then;

/** The context to restore when the awaiting function resumes. */
export const snapshot = () => shared.current;

/** What to await in place of `value`: a rejection becomes a `Failure`, so the continuation always runs `resume`. */
export function settle(value) {
  if (value === null || (typeof value !== "object" && typeof value !== "function")) return value;
  if (typeof value.then !== "function") return value;
  return then.call(Promise.resolve(value), undefined, fail);
}

/** Restores `frame` once an `await` returned `value`, rethrowing what the awaited promise rejected with. */
export function resume(frame, value) {
  shared.current = frame;
  if (value instanceof Failure) throw value.error;
  return value;
}

/** Runs `fn` in `frame` and restores the previous context afterwards. */
export function runIn(frame, fn, self, args) {
  const previous = shared.current;
  shared.current = frame;
  try {
    return fn.apply(self, args);
  } finally {
    shared.current = previous;
  }
}

/** `fn` bound to `frame`, or to the context running now. */
export function bind(fn, frame = shared.current) {
  if (typeof fn !== "function") return fn;
  return function bound(...args) {
    return runIn(frame, fn, this, args);
  };
}

/** The current store of `storage`. */
export const read = (storage) => shared.current?.get(storage);

/** The current context with `storage` holding `store`, or without it when `store` is `undefined`. */
export function withStore(storage, store) {
  const next = new Map(shared.current);
  if (store === undefined) next.delete(storage);
  else next.set(storage, store);
  return next.size ? next : undefined;
}

/** Makes `frame` the current context, for code that cannot wrap a callback, such as `enterWith`. */
export const enter = (frame) => {
  shared.current = frame;
};

/** A one-argument callback bound to `frame`: `.then` handlers run once per settled promise, so this stays lean. */
function bindHandler(fn, frame) {
  if (typeof fn !== "function") return fn;
  return (value) => {
    const previous = shared.current;
    shared.current = frame;
    try {
      return fn(value);
    } finally {
      shared.current = previous;
    }
  };
}

/** Binds `.then` callbacks and timers to the context they were registered in; the server only. */
function install() {
  if (shared.installed) return;
  shared.installed = true;
  Promise.prototype.then = function (onFulfilled, onRejected) {
    const frame = shared.current;
    return then.call(this, bindHandler(onFulfilled, frame), bindHandler(onRejected, frame));
  };
  for (const name of ["setTimeout", "setInterval", "setImmediate", "queueMicrotask"]) {
    const schedule = globalThis[name];
    if (typeof schedule !== "function") continue;
    globalThis[name] = function (callback, ...rest) {
      return schedule.call(this, bind(callback), ...rest);
    };
  }
}

// Set by `volt build` when the app uses `next/headers`, `after()`, `connection()` or `AsyncLocalStorage`; other
// apps keep native `.then` and timers. Never in the browser.
if (process.env.__VOLT_ASYNC_CONTEXT__ === true && typeof document === "undefined") install();
