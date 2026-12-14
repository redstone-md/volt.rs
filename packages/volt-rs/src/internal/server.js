import { configs, handle, middleware } from "./handlers.js";
import { afterRegister, instrument } from "./instrumentation.js";
import { flightEnabled, renderFlight } from "./flight.js";
import { resolveProps, staticPaths } from "./pages.js";
import { isPages, loadRoute, respond } from "./render.js";
import { createRequest, finish, runWithRequest } from "./request.js";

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
    /**
     * Pages Router props for a client navigation (`/_volt/data`); with Server Components, the Flight payload
     * of an App Router page.
     */
    async props(payload) {
      const { request: incoming, ...state } = JSON.parse(payload);
      const route = await loadRoute(routes, state.route);
      if (!isPages(route) && flightEnabled()) {
        const request = createRequest(incoming?.headers);
        const flight = await runWithRequest(request, () => renderFlight(route, state)).finally(() => finish(request));
        return JSON.stringify({ data: state.data, flight });
      }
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
