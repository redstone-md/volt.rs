import { Fragment, createElement as h } from "react";
import { renderToReadableStream, renderToString } from "react-dom/server";
import DefaultDocument, { DocumentContext } from "../document.js";
import { ACCESS_FIELDS, accessStatus, isNotFound, readRedirect } from "./errors.js";
import { configs, handle, middleware } from "./handlers.js";
import { afterRegister, instrument, pageRequest, reportError } from "./instrumentation.js";
import { localeFields, resolveProps, staticPaths } from "./pages.js";
import { createRequest, finish, runWithRequest } from "./request.js";
import { App, ERROR_ROUTE, NOT_FOUND_ROUTE, ServerInsertedHTMLContext, createView } from "./router.js";

const isPages = (route) => route?.kind === "pages";

/**
 * The request a page state renders for. A symbol key survives the `{ ...state }` copies and is never
 * serialized, so the request reaches the render result without the async context, which apps that do not
 * use it go without.
 */
const REQUEST = Symbol("request");

async function loadRoute(routes, id) {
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
  if (mode === "string") {
    const html = renderToString(element);
    return { html, head: inserted.head(), status, ...fields };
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
  const shell = { status, route: state.route, incomplete, head: inserted.head(), dynamic, ...fields };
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
function respond(routes, options, payload, mode, sink) {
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

/** The page module followed by its layouts, innermost first. */
const modules = (route) => [route.page, ...route.segments.map((segment) => segment.layout).reverse()].filter(Boolean);

/** First `dynamicParams` export, the page taking precedence over its layouts. */
function dynamicParams(route) {
  const found = modules(route).find((module) => typeof module.dynamicParams === "boolean");
  return found ? found.dynamicParams : true;
}

/** Route segment config `dynamic`, the page taking precedence over its layouts. */
function dynamicMode(route) {
  return modules(route).find((module) => typeof module.dynamic === "string")?.dynamic ?? "auto";
}

const isoDate = (value) => (value instanceof Date ? value.toISOString() : value == null ? null : String(value));

/** Sitemap entries as `voltrs::SitemapEntry` reads them. */
const sitemapEntries = (entries) =>
  (entries ?? []).map((entry) => ({
    url: entry.url,
    lastModified: isoDate(entry.lastModified),
    changeFrequency: entry.changeFrequency ?? null,
    priority: typeof entry.priority === "number" ? entry.priority : null,
  }));

/**
 * Params of every path to prerender. Layout generators run first (outermost first); each later
 * generator is called once per parent result with `{ params }`, as in the Next.js App Router.
 */
async function generateParams(route) {
  const generators = [...route.segments.map((segment) => segment.layout), route.page]
    .map((module) => module?.generateStaticParams)
    .filter((fn) => typeof fn === "function");
  if (!generators.length) return null;
  let sets = [{}];
  for (const generate of generators) {
    const next = [];
    for (const params of sets) {
      for (const child of (await generate({ params })) ?? []) next.push({ ...params, ...child });
    }
    sets = next;
  }
  return sets;
}

/**
 * Ids of the sitemaps `generateSitemaps` splits off, or `null` when it is missing or lists none: then the
 * sitemap function runs without an id and serves one ordinary sitemap. An id that cannot be a file name
 * (empty, or with a slash or a control character) is left out with a warning.
 */
async function sitemapIds(module) {
  if (typeof module.generateSitemaps !== "function") return null;
  const ids = [];
  for (const entry of (await module.generateSitemaps()) ?? []) {
    const id = String(entry?.id ?? "");
    if (id && !/[\\/\u0000-\u001f]/.test(id)) ids.push(id);
    else console.warn(`generateSitemaps: skipped id ${JSON.stringify(id)}, which cannot name a file`);
  }
  return ids.length ? ids : null;
}

/** Installs the render protocol used by the Rust SSR engine. */
export function createServer(routes, options = {}) {
  instrument(options.instrumentation);
  globalThis.__VOLT__ = {
    /** The page rendered with `renderToString` (`[server] streaming = false`). */
    render: afterRegister((payload) => respond(routes, options, payload, "string")),
    /**
     * The complete page with every Suspense boundary resolved, for caches, prerendering and crawlers,
     * written to `sink` like `stream` once it is ready.
     */
    document: afterRegister((payload, sink) => respond(routes, options, payload, "complete", sink)),
    /**
     * Streams the page to `sink` (`shell(json)`, then `write(bytes)` per chunk) and resolves to `""`;
     * Pages Router pages and redirects resolve to a complete result instead.
     */
    stream: afterRegister((payload, sink) => respond(routes, options, payload, "stream", sink)),
    /**
     * Default export of `app/sitemap.ts`, `app/robots.ts` or `app/manifest.ts`, as JSON, with the module's
     * `revalidate` and whether it renders on every request (`dynamic = "force-dynamic"` or `revalidate = 0`).
     * `payload` is the route name, or `{ name, id }` for one sitemap split off by `generateSitemaps`, whose
     * ids are returned as `ids`; without an id, a split sitemap returns only its ids.
     */
    async metadataRoute(payload) {
      const { name, id } = payload.startsWith("{") ? JSON.parse(payload) : { name: payload };
      const module = options.metadata?.[name];
      if (!module) throw new Error(`no metadata route \`${name}\``);
      const ids = name === "sitemap" ? await sitemapIds(module) : null;
      let value = null;
      if (!ids) {
        value = typeof module.default === "function" ? await module.default() : module.default;
      } else if (id != null && ids.includes(id)) {
        // As in Next.js 16, the sitemap function receives its id as a promise of a string.
        value = typeof module.default === "function" ? await module.default({ id: Promise.resolve(id) }) : [];
      }
      const revalidate = typeof module.revalidate === "number" && module.revalidate > 0 ? module.revalidate : null;
      return JSON.stringify({
        value: name === "sitemap" ? sitemapEntries(value) : (value ?? {}),
        ids,
        revalidate,
        dynamic: module.dynamic === "force-dynamic" || module.revalidate === 0,
      });
    },
    /** Runs a route handler (`route.ts`): `sink.shell(head)`, then `sink.write(bytes)` per body chunk. */
    handle: afterRegister((payload, sink) => handle(options.handlers ?? {}, payload, sink)),
    /** Runs `middleware.ts`, answering like `handle`; `NextResponse.next()` and `rewrite()` set marker headers. */
    middleware: afterRegister((payload, sink) => middleware(options.middleware ?? {}, payload, sink)),
    /** `dynamic`, `revalidate` and the methods of every route handler, for `volt build`. */
    handlers: () => JSON.stringify(configs(options.handlers ?? {})),
    /** Pages Router props for a client navigation (`/_volt/data`). */
    async props(payload) {
      const state = JSON.parse(payload);
      const route = await loadRoute(routes, state.route);
      if (!isPages(route)) return JSON.stringify({ data: state.data });
      const result = await resolveProps(route, state);
      if (result.notFound) return JSON.stringify({ notFound: true });
      if (result.redirect) return JSON.stringify({ redirect: result.redirect });
      return JSON.stringify({ data: result.props });
    },
    async routes() {
      const configs = [];
      for (const id of Object.keys(routes)) {
        const route = await loadRoute(routes, id);
        const page = route.page ?? {};
        if (!isPages(route)) {
          configs.push({
            id,
            revalidate: typeof page.revalidate === "number" ? page.revalidate : null,
            dynamic: dynamicMode(route),
            dynamicParams: dynamicParams(route),
            staticParams:
              typeof page.getStaticPaths === "function" ||
              modules(route).some((module) => typeof module.generateStaticParams === "function"),
          });
          continue;
        }
        configs.push({
          id,
          revalidate: null,
          dynamic: typeof page.getServerSideProps === "function" ? "force-dynamic" : "auto",
          static: typeof page.getStaticProps === "function" && typeof page.getServerSideProps !== "function",
          staticParams: typeof page.getStaticProps === "function" && typeof page.getStaticPaths === "function",
        });
      }
      return JSON.stringify(configs);
    },
    /** Build-time paths of a dynamic route (`getStaticPaths` or `generateStaticParams`), evaluated by `volt build`. */
    async staticParams(id) {
      const route = await loadRoute(routes, id);
      const page = route.page;
      if (!page) return "null";
      if (typeof page.getStaticPaths === "function") {
        const { paths, fallback } = await staticPaths(page, id);
        return JSON.stringify({ params: [], paths, dynamicParams: fallback !== false });
      }
      const params = await generateParams(route);
      return JSON.stringify(params ? { params, paths: [], dynamicParams: dynamicParams(route) } : null);
    },
  };
}
