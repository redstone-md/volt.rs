# Changelog

## Unreleased

- Cache tags: a loader calls `ctx.cache_tag("posts")` to tag the page it renders, and `ctx.revalidate_tag("posts")` or `voltrs::revalidate_tag("posts")` purges every cached page with that tag, prerendered ones included. Like `revalidateTag` in Next.js, the action also tells the client to drop its route data.
- `generateSitemaps` in `app/sitemap.ts` splits the sitemap into `/sitemap/<id>.xml` parts, with the id passed as a promise as in Next.js 16. `/sitemap.xml` becomes a sitemap index of the parts, `#[sitemap]` providers get their own part at `/sitemap-providers.xml`, unknown ids answer 404, and `volt export` writes every part.
- `instrumentation.ts` at the project root or in `src/`: each render worker runs `register()` before its first request, and `onRequestError(error, request, context)` reports errors of page renders, route handlers and middleware, as in Next.js 15 and later.
- The server bundle's QuickJS bytecode is saved next to it as `server-<hash>.qbc`, which `volt build` leaves in place, so the server starts without parsing the bundle. Time to the first response of the default template drops from about 70 ms to 40 ms, and from about 700 ms to 400 ms with 10% of a CPU. The file is checked against the voltrs and QuickJS versions and the bundle source, and compiled again when it does not match.
- Server `fetch` refuses IPv6 site-local addresses (`fec0::/10`) unless allowed, and follows a query-only redirect (`?page=2`) on the same path. Hrefs starting with `/\` are collapsed to one `/`, so they cannot leave the site, and a failed image cache write removes its temporary file.
- SSR workers no longer leak memory on every streamed render. React schedules its last flush as a timer after the render promise resolves; workers left that timer queued, so each request kept its render tree alive until the heap reached `memory_limit_mb` and every render failed with a 500. Workers now run due timers once their renders settle. Under `oha -c 64` for 10 s on 4 CPUs, RSS after load drops from 470 MB to 59 MB.
- Elastic render pool: the server starts with `[server] min_workers` (default 1) QuickJS workers, starts more while requests wait in the queue, up to `[server] workers`, and stops workers above the minimum after `[server] worker_idle_secs` (default 30) without a request. `workers = 0` now means the CPU count up to 4, which keeps the process under 70 MB on many-core machines; set `workers` to go higher. Idle RSS of the default template drops from 30 MB to 18 MB on 4 CPUs.
- SSR workers start their first garbage collection at 2 MB of heap growth instead of 8 MB. On the default template under `oha -c 256`, peak RSS drops from 71 MB to 59 MB with no measurable change in throughput.
- `forbidden()` and `unauthorized()` from `volt-rs/navigation` and `next/navigation` render the nearest `forbidden.tsx` or `unauthorized.tsx` with status 403 or 401, on the server and after client navigation; without a file, a built-in page renders inside the root layout. Route handlers that throw them answer 403 or 401.
- Pages rendered with a status other than 200 (a nested `not-found`, `forbidden` or `unauthorized`) are sent with a private `Cache-Control`, even on cached routes.
- `useLinkStatus()` from `volt-rs/link` and `next/link` reports `{ pending }` for the nearest `<Link>` while the navigation it started is in flight, and `<Link onNavigate>` can cancel a client-side navigation with `event.preventDefault()`.
- `useReportWebVitals(callback)` from `volt-rs/web-vitals` and `next/web-vitals` reports CLS, FCP, INP, LCP and TTFB through the `web-vitals` library.
- SSR workers run the server bundle, the polyfills and `Intl` from QuickJS bytecode compiled once per process, without the source text. A worker started by the pool or after a dev reload evaluates the bundle in about 1 ms instead of 27 ms, and each heap is about 1.9 MB smaller. `Function.prototype.toString` returns no source for functions of the server bundle.

## 0.0.4

- Guards: `#[action(guard = signed_in)]`, `#[loader("/admin", guard = signed_in, guard = admin)]` and `#[get("/api/x", guard = ...)]` run `async fn(&Ctx) -> Result<()>` checks in order before the handler (before an action's input is decoded); the first error answers the request.
- Request extensions: `ctx.insert_extension(value)`, `ctx.extension::<T>()` and `ctx.require_extension::<T>()` pass values from guards and Rust middleware to handlers.
- Signed and private cookies: `ctx.set_signed_cookie` / `ctx.signed_cookie` (HMAC-SHA256) and `ctx.set_private_cookie` / `ctx.private_cookie` (ChaCha20-Poly1305), keyed by `VOLT_SECRET` or `App::secret`, bound to the cookie name and its `Max-Age`. `Cookie::name()` and `Cookie::value()` are public.
- Lifecycle: `App::on_start` hooks run before the port is bound (an error stops the start), `App::task` starts background tasks once the server listens, and `App::on_stop` hooks run after shutdown. `ctx.spawn` and `AppHandle::spawn` run futures past the response and return their `JoinHandle`; on SIGINT/SIGTERM `AppHandle::stopping()` resolves and the server waits up to 10 seconds for open requests and every tracked task.
- `Intl` in server rendering: `NumberFormat`, `DateTimeFormat`, `PluralRules`, `RelativeTimeFormat`, `ListFormat`, `Collator`, `Locale` and the `toLocaleString` methods for 44 locales, built from ICU's CLDR data and checked against ICU, so formatted numbers and dates hydrate without mismatches.
- `Ctx::from_request(http::Request<Bytes>, State)` builds a context outside the server for tests; `State` is public with `State::insert`.

## 0.0.3

- `volt build` and `volt dev` on Windows no longer fail with "Bundling CSS is no longer supported": the project root is resolved without the `\\?\` verbatim prefix, so stylesheet imports are recognised again.
- Releases publish to npm and crates.io with trusted publishing (OIDC) instead of long-lived tokens.

## 0.0.2

- Route handlers: `app/**/route.ts` exporting `GET`, `POST`, `PUT`, `PATCH`, `DELETE`, `HEAD` and `OPTIONS` run in QuickJS after Rust API routes and before pages, with `{ params }`, automatic `HEAD`, `OPTIONS` and 405 answers, string, JSON and binary bodies, `ReadableStream` bodies streamed chunk by chunk (server-sent events) past the render deadline, and `dynamic = "force-static"` `GET` handlers prerendered by `volt build` (and written by `volt export`). A page and a handler for the same URL fail the build.
- `middleware.ts` (or `proxy.ts`) at the root or in `src/`, after Rust middleware: `NextResponse.next()` with response headers, cookies and request header overrides, `redirect()`, same-origin `rewrite()` and proxied rewrites to other origins, or any `Response`; also applied to the target of client navigations. `config.matcher` uses Next.js path patterns with `has` / `missing` conditions, read at build time and matched in Rust (lookaround patterns in QuickJS). The matcher, `nextUrl` and routing read one normalized path (slashes collapsed, dot segments resolved, percent-encoding canonical), so encoded paths cannot bypass middleware; `/_volt/data` targets must start with `/`. Under a base path, `nextUrl.pathname` leaves it out and `nextUrl.basePath` holds it. Middleware does not run for server actions.
- `next/server` exports `NextRequest` (`nextUrl`, `cookies`), `NextResponse` (`json`, `redirect`, `rewrite`, `next`, `cookies`), `NextURL` and `userAgent`.
- The server runtime has `Request`, `Response`, `Headers`, `FormData` (urlencoded and multipart), `Blob`, `File` and a WHATWG-style `URL` with setters, and `fetch` backed by a Rust HTTP client with rustls. Workers keep serving while a `fetch` is in flight. `[server] fetch_allow` limits the hosts it reaches (by default any host that resolves to public addresses only) and `[server] fetch_timeout_secs` its duration.
- React Fast Refresh in `volt dev`: component edits apply in place and keep state. Development client builds run the React Refresh transform on app modules and emit one stably named file per module; `volt dev` sends the changed modules over the dev event stream; the page evaluates again only the modules newer than its copy, together with the importers of changed modules that are not refresh boundaries (constants, helpers, hooks), and calls `performReactRefresh()`, falling back to a reload for changes that cannot be applied in place. Development assets are revalidated with an `ETag`. Production builds contain no refresh code. `volt-rs` depends on `react-refresh`.
- Build errors, render errors and runtime errors in `volt dev` show in an overlay above the running page instead of replacing it, and close on the next successful update. A render error with no `error.tsx` no longer unmounts the app in development, so the fix renders it again. Stylesheet swaps load the new CSS file.
- Images: `/_volt/image` negotiates `[images] formats` (`image/avif` with rav1e, `image/webp`) by `Accept`, caches each format separately and answers with `Vary: Accept`, `ETag`/304, `Content-Security-Policy` and `Content-Disposition`. Remote images matching `[[images.remote_patterns]]` (`protocol`, `hostname` with `*.`/`**.`, `port`, `pathname` glob, `search`) are fetched with timeouts, a 20 MB limit, a `Content-Type` check and checked redirects, and cached on disk for `minimum_cache_ttl`; local and private addresses need `dangerously_allow_local_ip`. SVG needs `dangerously_allow_svg`; `max_pixels` and `max_dimension` refuse decompression bombs before decoding; animated images pass through and EXIF orientation is applied. `device_sizes`, `image_sizes` and `qualities` (default `[75]`; other `q` values are refused) are configurable and shared with `<Image>`, which rounds `quality` to the closest. Remote paths with encoded dot segments or slashes are refused, origins are asked only for formats volt decodes, AVIF originals go only to clients that accept AVIF, and one 10-second budget covers a download with its redirects. Concurrent requests for one original or variant are coalesced, AVIF encodes use at most half of the workers, and cached variants are keyed by the SVG and size limits.
- `<Image>`: `placeholder="blur"` with build-time `blurDataURL` for static imports (blurred with an SVG filter and removed on load), `data:` placeholders, `overrideSrc`, `preload`, `onLoad`/`onError` (also for images loaded before hydration), `sizes`-aware `srcset` widths, remote URLs optimized only when allowed, `getImageProps()` and `isAllowedRemote()`. `fill` no longer forces `object-fit: cover`, as in Next.js.
- Streaming SSR: dynamic pages render with `renderToReadableStream` in QuickJS and stream the shell, then every Suspense boundary as it resolves (`use(promise)`, `React.lazy`, `dynamic()`), with gzip flushed per chunk. `notFound()` and `redirect()` raised before the shell set the status code. Cached and prerendered pages and crawlers (`[server] bots`) get the complete document with every boundary resolved; `[server] streaming = false` keeps `renderToString`.
- A render worker interleaves up to 8 renders that wait on timers, and server timers follow the wall clock. A render that passes its 10-second deadline or waits on a promise nothing resolves is aborted: the document is completed with the pending boundaries rendered in the browser, and it is not cached.
- `TextEncoder` and `TextDecoder` in the server runtime are native, and complete documents are collected in Rust instead of being decoded in JavaScript.
- `dynamic()` server-renders its content in place and honours `ssr: false`.
- Client navigation to a route with `loading.tsx` shows the target layouts and loading UI at once while the loader data and page chunk load.
- Parallel routes: `@slot` folders render as layout props next to `children`, each with its own pages, boundaries and nested segments; unmatched slots keep their state on client navigation and render `default.tsx` on hard loads (404 without one). URLs that only a slot matches keep the page on client navigation and render the segment's `default.tsx` on hard loads; a page matching the same URL always wins. Slot pages can have Rust loaders, whose failures render the slot's own `not-found.tsx` or `error.tsx`; `useParams` and `useData` inside a slot read the slot page's.
- Intercepting routes: `(.)`, `(..)`, `(..)(..)` and `(...)` folders render instead of the target route on client navigation (into a slot, keeping the current page, or as the page), while hard loads render the original route; back and forward restore how each entry was resolved. The client names its current route in an `x-volt-from` header on `/_volt/data`.
- Internationalized routing with `[i18n] locales`, `default_locale` and `locale_detection`: the default locale is unprefixed and others live under `/<locale>/...` for both routers; `/` redirects by the `VOLT_LOCALE` / `NEXT_LOCALE` cookie or `Accept-Language`; `ctx.locale()` in loaders and actions; `useLocale()` and `useI18n()` in `volt-rs/navigation`; `<Link locale>` and `router.push(url, { locale })`; `locale`, `locales` and `defaultLocale` in `next/router` and the Pages Router data functions; automatic `hreflang` alternates, localized `sitemap.xml` with `xhtml:link` alternates, and prerendering per locale. `[[redirects]]` match below every locale prefix (`locale = false` opts out), localized redirects leave API routes and `public/` files alone, and `revalidate_path("/de/...")` purges only that locale.
- Pages Router next to the App Router: `pages/` routes, `_app`, `_document` (`next/document`), `404`, `500` / `_error`, `getServerSideProps`, `getStaticProps` with `revalidate`, `getStaticPaths` prerendering, Rust loader props merged into page props, and `next/router` (`volt-rs/router`) with `useRouter`, `withRouter`, the `Router` singleton and router events.
- `next` and `next/*` imports type-check through `volt-rs/env`.
- `generateStaticParams` (pages and layouts), `dynamicParams` and Pages Router `getStaticPaths`, evaluated at build time; generated paths are prerendered and listed in the sitemap.
- Stale-while-revalidate for `revalidate` pages with a single background regeneration.
- On-demand revalidation with `ctx.revalidate_path`, `ctx.revalidate_prefix`, `voltrs::revalidate_path` and `voltrs::revalidate_prefix`.
- `volt export` writes a static site with client navigation from exported route data.
- `[build] base_path`, `trailing_slash` (308 normalisation) and `export_dir`.
- `<Image>` serves original files when `[images] optimize = false`.
- `revalidate = 0` renders on every request; the page cache keeps on-demand pages within `[server] page_cache_mb` (LRU).
- `volt dev` no longer rebuilds on events of the `.volt` directory itself.
- CSS Modules: `*.module.css`, `*.module.scss` and `*.module.sass` export scoped class names, including `composes`.
- Sass and SCSS stylesheets compiled with grass; `@use` and `@import` resolve relative to the file and `node_modules`.
- Lightning CSS processing of non-Tailwind CSS: `@import` inlining, vendor prefixes and syntax lowering for the `browserslist` targets, minification in production.
- Relative `url()` references in CSS (including Tailwind output) are copied to the build with content hashes.
- `next/font/google` and `next/font/local` (also `volt-rs/font/*`): build-time `@font-face` generation, self-hosted Google Fonts cached in `.volt/cache/fonts`, font preloading for the root layout (or `pages/_app` in the Pages Router).
- Remote `@import`s are moved to the top of the combined stylesheet, `@import` of plain CSS from Sass and CSS modules is inlined, and relative `url()`s in Sass partials resolve relative to the partial.
- Sass and CSS module compile errors show their message and location; importing a CSS module always includes its CSS.
- Google fonts without `weight` fail with a clear error when the family catalog cannot be read; the cached catalog is refreshed weekly.
- PostCSS: projects with a `postcss.config.*` and `postcss` installed run their plugins; Tailwind also compiles through `@tailwindcss/postcss` when its CLI is not installed.
- `volt start` hands its process over to the Rust server, so stopping it also stops the server.
- Fractional numbers in page data keep their exact value between the HTML and `/_volt/data`.
- File uploads: `multipart/form-data` bodies for actions and API routes, a `voltrs::File` type for `#[model]` fields (`File`, `Option<File>`, `Vec<File>`), `ctx.multipart()` and `[server] body_limit_mb`.
- `createAction` sends files as multipart, `<Form>` posts `multipart/form-data` without JavaScript, and `<form action={action}>` works without JavaScript too.
- React 19 action hooks: actions work with React's `useActionState` and `useFormStatus`; `volt-rs/actions` adds a `useActionState` that returns action errors.
- `Error::validation` answers 422 with `fieldErrors`, exposed as `ActionError.fieldErrors`, `useAction().fieldErrors` and the `useActionState` error.
- `ctx.revalidate()`, `ctx.revalidate_path()` and `ctx.revalidate_prefix()` also drop matching route data on the client, refreshing the current route when it matches. Actions that set cookies refresh the client's route data automatically (the shared server cache is left alone).
- Without JavaScript, `useActionState` forms from `volt-rs/actions` get their returned state or field errors back on the redirected page, and a `permalink` posts the form to that page.
- Nested objects next to files in a multipart action input are decoded from JSON fields.
- Uploaded file names drop control characters, and `.`/`..` become empty. No-JavaScript submissions return only to local paths.
- Form field grouping is linear in the number of fields.
- Metadata files in `app/`: `favicon.ico`, `icon.*`, `apple-icon.*`, `opengraph-image.*` (with `.alt.txt`), `twitter-image.*`, `manifest.json` / `manifest.webmanifest`, `robots.txt` and `sitemap.xml` are served at their Next.js URLs (hashed URLs cached forever, plain ones with an ETag) and added to the metadata of every route below their segment, with sizes and types.
- `app/sitemap.ts`, `app/robots.ts` and `app/manifest.ts` metadata routes, evaluated in QuickJS (`__VOLT__.metadataRoute`); `sitemap.ts` replaces the automatic sitemap and is merged with `#[sitemap]` providers. `MetadataRoute` types.
- `app/global-error.tsx` replaces the root layout when it throws in the browser or while rendering the error page on the server, and is the server error page when there is no root `error.tsx`.
- Nested `not-found.tsx` files handle `notFound()` during server rendering too, inside their layouts, with status 404 and `noindex`.
- `useSelectedLayoutSegment` and `useSelectedLayoutSegments`, `useServerInsertedHTML` (injected into the head of server-rendered pages), and `unstable_noStore` / `connection` no-ops; `next/cache` and `next/server` resolve to `volt-rs/cache` and `volt-rs/server`.
- `export const dynamic = "force-static"` caches one render per pathname without the query (also for routes with a Rust loader), `"error"` fails the build for routes with a Rust loader, and `dynamic` is read from layouts too. Other segment config exports (`fetchCache`, `runtime`, ...) are ignored.
- Error and not-found boundaries reset on navigation instead of remounting, so layouts nested in them keep their state; templates remount when the segment below them changes, as in Next.js.
- The subtree below a layout remounts when one of its segments changes (`/items/1` to `/items/2`), as in Next.js, while the layout keeps its state.
- `force-static` routes run their Rust loader with a request without query, cookies or headers, so no visitor's data is shared through the cache; client navigations get the same data.
- Metadata files under catch-all segments (`app/docs/[...slug]/icon.png`) are served; route patterns accept segments after a catch-all.
- Two metadata files resolving to the same URL fail the build; `volt export` copies metadata files of dynamic segments under each exported path.
- `sitemap.ts`, `robots.ts` and `manifest.ts` output is cached, honouring `revalidate` and `dynamic = "force-dynamic"` exports.

## 0.0.1

First release.

- App Router file conventions: pages, nested layouts, loading, error, not-found and template files, dynamic, catch-all, optional catch-all segments and route groups.
- Server-side rendering of React 19 in a pool of QuickJS workers, hydration and client-side navigation with prefetching and scroll restoration.
- Rust loaders, server actions and API routes with a generated, typed TypeScript client (`@volt/api`).
- `<Form>` with progressive enhancement, `useAction`, `ActionError`, CSRF protection for actions.
- Metadata API, JSON-LD, automatic `sitemap.xml`, `robots.txt` and `llms.txt`.
- `Link`, `Image` with on-demand resizing, `Script`, `Head`, `dynamic` and `next/*` import compatibility.
- rolldown bundling with per-route code splitting, Tailwind CSS v4, shadcn/ui-ready templates.
- Static prerendering, `revalidate` caching, Brotli and gzip precompression, security headers, redirects, rewrites.
- `volt` CLI: `new`, `dev` with live reload and error overlay, `build`, `start`, `sdk`, `routes`.
