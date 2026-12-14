// `instrumentation.ts`: `register()` before the first request and `onRequestError()` for server errors.
import { accessStatus, readRedirect } from "./errors.js";

let hooks = {};
let ready = Promise.resolve();
/** Errors already reported, so an error seen by React and again by the caller is reported once. */
const reported = new WeakSet();

/** Runs `register()` of the instrumentation module; requests wait until it settles. */
export function instrument(module) {
  hooks = module ?? {};
  if (typeof hooks.register !== "function") return;
  ready = Promise.resolve()
    .then(() => hooks.register())
    .catch((error) => console.error("instrumentation register() failed:", error));
}

/** Wraps an entry point of the render protocol so it starts once `register()` has settled. */
export const afterRegister =
  (run) =>
  (...args) =>
    ready.then(() => run(...args));

/** Whether an error is control flow (`redirect()`, `notFound()`, an aborted render) rather than a failure. */
const expected = (error) => accessStatus(error) !== null || Boolean(readRedirect(error)) || error?.volt === "abort";

/**
 * Calls `onRequestError(error, request, context)` as Next.js does. `request` is `{ path, method, headers }`;
 * `context` has `routerKind`, `routePath`, `routeType` and `renderSource`. Resolves once the hook settles.
 */
export async function reportError(error, request, context) {
  const report = hooks.onRequestError;
  if (typeof report !== "function" || expected(error)) return;
  if (error !== null && typeof error === "object") {
    if (reported.has(error)) return;
    reported.add(error);
  }
  try {
    await report(error, request, { revalidateReason: undefined, ...context });
  } catch (failure) {
    console.error("instrumentation onRequestError() failed:", failure);
  }
}

/** The `request` argument of `onRequestError` for a page render, which carries no headers. */
export const pageRequest = (state) => ({ path: `${state.pathname}${state.search ?? ""}`, method: "GET", headers: {} });

/** The `request` argument for a route handler or middleware call. */
export function handlerRequest(input) {
  // No prototype, so a header named like an Object.prototype member is not merged into it.
  const headers = Object.create(null);
  for (const [name, value] of input.headers ?? []) {
    const seen = headers[name];
    headers[name] = seen === undefined ? value : [].concat(seen, value);
  }
  const url = new URL(input.url);
  return { path: `${url.pathname}${url.search}`, method: input.method, headers };
}
