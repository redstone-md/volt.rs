// The request a server render, route handler or middleware call runs for, for `next/headers` and `after()`.
import { AsyncLocalStorage } from "../async-hooks.js";
import { RequestCookies, ResponseCookies } from "../server.js";

// Shared with the Server Components bundle of `[build] rsc = true`, which has its own copy of this module.
const storage = (globalThis.__VOLT_REQUEST_STORAGE__ ??= new AsyncLocalStorage());

/** Headers that refuse changes once built, as `headers()` returns them. */
class ReadonlyHeaders extends Headers {
  constructor(init) {
    super(init);
    this._locked = true;
  }
  append(name, value) {
    if (this._locked) throw readonly("Headers");
    super.append(name, value);
  }
  set(name, value) {
    if (this._locked) throw readonly("Headers");
    super.set(name, value);
  }
  delete(name) {
    if (this._locked) throw readonly("Headers");
    super.delete(name);
  }
}

const readonly = (what) =>
  new TypeError(`${what} can only be modified in a Server Action or Route Handler, not while rendering`);

/**
 * The store of one request. `headers` are `[name, value]` pairs; `mutable` lets `cookies().set()` write
 * `Set-Cookie` headers (route handlers and middleware); a `fixed` (`force-static`) render sees no headers and
 * stays static when it reads them.
 */
export function createRequest(pairs = [], mutable = false, fixed = false) {
  let headers, cookies, setCookies;
  // Built on first use: most requests never read them, and middleware runs on every one.
  return {
    fixed,
    mutable,
    get headers() {
      return (headers ??= new ReadonlyHeaders(pairs));
    },
    get cookies() {
      return (cookies ??= new RequestCookies(new Headers(pairs)));
    },
    get setCookies() {
      return (setCookies ??= new ResponseCookies(new Headers()));
    },
    /** Whether `cookies().set()` wrote anything, without building the jar. */
    get wroteCookies() {
      return setCookies !== undefined;
    },
    /** Whether the render read the request, so its output must not be shared. */
    dynamic: false,
    after: [],
  };
}

/** Runs `fn` with `request` as the current request. */
export const runWithRequest = (request, fn) => storage.run(request, fn);

/** The current request, marked as read; throws outside of one, as Next.js does. */
export function useRequest(api) {
  const request = storage.getStore();
  if (!request && typeof document !== "undefined") {
    throw new Error(
      `\`${api}\` only runs on the server: page components also render in the browser unless ` +
        "`[build] rsc = true` makes them Server Components, so read the request in a route handler, middleware " +
        "or a Rust loader",
    );
  }
  if (!request) throw new Error(`\`${api}\` was called outside a request scope`);
  if (!request.fixed) request.dynamic = true;
  return request;
}

/** The current request, if any, without marking it as read. */
export const currentRequest = () => storage.getStore();

/** Appends the cookies set with `cookies().set()` to a handler's response. */
export function applyCookies(request, response) {
  if (!request.wroteCookies) return response;
  for (const cookie of request.setCookies._headers.getSetCookie()) response.headers.append("set-cookie", cookie);
  return response;
}

/** Runs the `after()` callbacks of a finished request in its context; their failures are only logged. */
export function finish(request) {
  if (!request.after.length) return;
  const tasks = request.after.splice(0);
  setTimeout(() =>
    runWithRequest(request, async () => {
      for (const task of tasks) {
        try {
          await (typeof task === "function" ? task() : task);
        } catch (error) {
          console.error("after() callback failed:", error);
        }
      }
    }),
  );
}

// `connection()` lives in `volt-rs/navigation`, which also runs in the browser, so it reaches the request here.
globalThis.__volt_connection = () => {
  if (storage.getStore()) useRequest("connection()");
};
