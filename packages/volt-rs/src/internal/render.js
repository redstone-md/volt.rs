// Server rendering of a page state: the App or Pages Router tree, its error and access fallbacks, and the
// render result the Rust engine reads.
import { Fragment, createElement as h } from "react";
import { renderToReadableStream, renderToString } from "react-dom/server";
import DefaultDocument, { DocumentContext } from "../document.js";
import { ACCESS_FIELDS, accessStatus, isNotFound, readRedirect } from "./errors.js";
import { flightScript } from "./flight.js";
import { pageRequest, reportError } from "./instrumentation.js";
import { localeFields, resolveProps } from "./pages.js";
import { createRequest, finish, runWithRequest } from "./request.js";
import { App, ERROR_ROUTE, NOT_FOUND_ROUTE, ServerInsertedHTMLContext, createView } from "./router.js";

export const isPages = (route) => route?.kind === "pages";

/**
 * The request a page state renders for. A symbol key survives the `{ ...state }` copies and is never
 * serialized, so the request reaches the render result without the async context, which apps that do not
 * use it go without.
 */
const REQUEST = Symbol("request");

export async function loadRoute(routes, id) {
  const entry = routes[id] ?? routes[NOT_FOUND_ROUTE];
  const module = typeof entry === "function" ? await entry() : entry;
  return module.default ?? module;
}

/** Renders the Pages Router document on the server, with the app tree inside `<Main />`. */
async function renderDocument(document, main, state) {
  const Doc = document?.default ?? DefaultDocument;
  const query = { ...(state.searchParams ?? {}), ...(state.params ?? {}) };
  const context = {
    pathname: state.route,
    query,
    asPath: `${state.pathname}${state.search ?? ""}`,
    ...localeFields(state),
    renderPage: () => ({ html: "", head: [] }),
    defaultGetInitialProps: (ctx) => DefaultDocument.getInitialProps(ctx),
  };
  const props = typeof Doc.getInitialProps === "function" ? await Doc.getInitialProps(context) : {};
  return renderToString(h(DocumentContext.Provider, { value: { main, locale: state.locale } }, h(Doc, props ?? {})));
}

/**
 * Collects `useServerInsertedHTML` callbacks of one render. They run once the tree (or, when streaming, its
 * shell) is complete and what they return goes into the head.
 */
function insertedHTML() {
  const callbacks = [];
  return {
    wrap: (element) => h(ServerInsertedHTMLContext.Provider, { value: (callback) => callbacks.push(callback) }, element),
    head() {
      const nodes = callbacks.map((callback) => callback()).filter((node) => node != null && node !== false);
      return nodes.length ? renderToString(h(Fragment, null, ...nodes)) : "";
    },
  };
}

/**
 * Renders an App Router tree, with `fields` added to its result. `"string"` uses `renderToString`. The other
 * modes report the shell to `sink.shell(json)` and each chunk to `sink.write(bytes)`, then resolve to `null`:
 * `"complete"` waits for every Suspense boundary first, `"stream"` writes chunks as React flushes them. A
 * `notFound()` or `redirect()` raised before the shell is sent is thrown, so it still decides the status code,
 * even when a Suspense boundary caught it. `sink.abort(reason)`, called by the engine when the render runs out
 * of time, makes React finish the document with the boundaries still pending rendered in the browser.
 */
async function renderView(routes, state, mode, sink, fields = {}) {
  const initial = await createView(routes, state);
  const inserted = insertedHTML();
  const element = inserted.wrap(h(App, { routes, initial }));
  const status = state.status ?? 200;
  // With Server Components, the browser hydrates from the same payload.
  const head = () => inserted.head() + (initial.flight ? flightScript(initial.flight) : "");
  if (mode === "string") {
    const html = renderToString(element);
    return { html, head: head(), status, ...fields };
  }
  let raised = null;
  const reports = [];
  const controller = new AbortController();
  sink.abort = (message) => {
    console.warn(`${state.pathname}: ${message}; pending Suspense boundaries are left to the browser`);
    controller.abort(Object.assign(new Error(message), { volt: "abort" }));
  };
  const stream = await renderToReadableStream(element, {
    signal: controller.signal,
    onError(error) {
      if (accessStatus(error) !== null || readRedirect(error)) raised ??= error;
      else if (error?.volt !== "abort") {
        console.error(error);
        reports.push(reportError(error, pageRequest(state), renderContext(state, "App Router")));
      }
      return typeof error?.digest === "string" ? error.digest : undefined;
    },
  });
  if (mode === "complete") await stream.allReady;
  if (raised) {
    controller.abort();
    throw raised;
  }
  const incomplete = controller.signal.aborted;
  const dynamic = state[REQUEST]?.dynamic ?? false;
  const shell = { status, route: state.route, incomplete, head: head(), dynamic, ...fields };
  if (!sink.shell(JSON.stringify(shell))) {
    controller.abort();
    return null;
  }
  const reader = stream.getReader();
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    if (!sink.write(value)) {
      // The client went away: stop rendering the remaining boundaries.
      controller.abort();
      await reader.cancel().catch(() => {});
      break;
    }
  }
  await Promise.all(reports);
  return null;
}

/**
 * Segments that may catch an access error of `status`, innermost first. `not-found` files below the root only:
 * the root one renders as the not-found route. `forbidden` and `unauthorized` include the root segment, which
 * always has one (the built-in page when the app has none).
 */
const accessLevels = (route, status) =>
  route.segments
    .map((segment, index) => (segment[ACCESS_FIELDS[status]] && (status !== 404 || index > 0) ? index : -1))
    .filter((index) => index >= 0)
    .reverse();

/** State and result fields of a page whose segment `index` renders its fallback for `status`. */
const accessFields = (status, index) => (status === 404 ? { notFound: index } : { access: { status, index } });

/**
 * Renders an App Router page. A `notFound()`, `forbidden()` or `unauthorized()` that reaches the shell is
 * retried with the innermost matching file shown in place of its segment's children, then the next one out
 * (the layout of that segment may be the one that threw). A `notFound()` no segment catches is left to the
 * root not-found page.
 */
async function renderApp(routes, route, state, mode, sink) {
  try {
    return await renderView(routes, state, mode, sink);
  } catch (error) {
    const status = accessStatus(error);
    if (status === null) throw error;
    for (const index of accessLevels(route, status)) {
      const fields = accessFields(status, index);
      try {
        return await renderView(routes, { ...state, ...fields, status }, mode, sink, fields);
      } catch (retry) {
        if (accessStatus(retry) === null) throw retry;
      }
    }
    throw error;
  }
}

/** Whether `global-error` can replace the document, when even the error page failed to render. */
async function hasGlobalError(routes, state) {
  if (state.route !== ERROR_ROUTE || state.globalError) return false;
  return Boolean((await loadRoute(routes, ERROR_ROUTE)).globalError);
}

/** `global-error` in place of the document. */
function renderGlobalError(routes, state, mode, sink) {
  const next = { ...state, globalError: true, status: state.status ?? 500 };
  return renderView(routes, next, mode, sink, { globalError: true });
}

async function renderPage(routes, options, state, mode, sink) {
  const route = await loadRoute(routes, state.route);
  if (!isPages(route)) return renderApp(routes, route, state, mode, sink);
  const result = await resolveProps(route, state);
  if (result.notFound) return notFound(routes, options, state, mode, sink);
  if (result.redirect) return { html: "", status: result.redirect.status, redirect: result.redirect };
  const next = { ...state, data: result.props };
  const initial = await createView(routes, next);
  const inserted = insertedHTML();
  const html = await renderDocument(options.document, inserted.wrap(h(App, { routes, initial })), next);
  return {
    html,
    head: inserted.head(),
    status: next.status ?? 200,
    data: next.data,
    static: result.static,
    revalidate: result.revalidate,
  };
}

async function notFound(routes, options, state, mode, sink) {
  if (state.route === NOT_FOUND_ROUTE) throw new Error("the not-found page itself reported not found");
  const next = { ...state, route: NOT_FOUND_ROUTE, status: 404, data: null };
  const rendered = await renderPage(routes, options, next, mode, sink);
  if (rendered === null) return null;
  return { ...rendered, status: 404, route: NOT_FOUND_ROUTE, static: false, revalidate: null };
}

/** The `context` argument of `onRequestError` for a page render. */
const renderContext = (state, routerKind) => ({
  routerKind,
  routePath: state.route,
  routeType: "render",
  renderSource: "server-rendering",
});

/**
 * A render result as the engine expects it: `""` once it was streamed to the sink. `dynamic` tells the server
 * the page read the request (`headers()`, `cookies()`, `connection()`), so it must not be cached or prerendered.
 */
const reply = (rendered, request) =>
  rendered === null ? "" : JSON.stringify({ ...rendered, dynamic: request.dynamic });

/**
 * Renders a page state, turning `notFound()` and `redirect()` into the not-found page and a redirect, and a
 * failed error page into `global-error`.
 */
export function respond(routes, options, payload, mode, sink) {
  // The request travels beside the state, which is sent to the browser, and never inside it.
  const { request: incoming, ...state } = JSON.parse(payload);
  const request = createRequest(incoming?.headers, false, incoming?.static);
  state[REQUEST] = request;
  const rendered = runWithRequest(request, () => respondTo(routes, options, state, mode, sink));
  return rendered.finally(() => finish(request));
}

async function respondTo(routes, options, state, mode, sink) {
  const request = state[REQUEST];
  try {
    return reply(await renderPage(routes, options, state, mode, sink), request);
  } catch (error) {
    const redirect = readRedirect(error);
    if (redirect) return JSON.stringify({ html: "", status: redirect.status, redirect });
    if (isNotFound(error) && state.route !== NOT_FOUND_ROUTE) {
      return reply(await notFound(routes, options, state, mode, sink), request);
    }
    // A route that fails to load is still reported, as an App Router error.
    const page = await loadRoute(routes, state.route).catch(() => null);
    const kind = isPages(page) ? "Pages Router" : "App Router";
    await reportError(error, pageRequest(state), renderContext(state, kind));
    if (await hasGlobalError(routes, state)) {
      return reply(await renderGlobalError(routes, state, mode, sink), request);
    }
    throw error;
  }
}
