# Configuration

All settings live in an optional `volt.toml` at the project root.

```toml
[site]
name = "Acme"                     # default title and og:site_name
url = "https://acme.dev"          # canonical origin for sitemap, robots and Open Graph
language = "en"

[server]
host = "0.0.0.0"
port = 3000
workers = 0                       # most QuickJS render workers, 0 = number of CPUs up to 4
min_workers = 1                   # workers kept running when idle; more start when requests queue up
worker_idle_secs = 30             # an extra worker exits after this long without a request
memory_limit_mb = 256             # heap limit per render worker
compress = true                   # gzip dynamic responses
page_cache_mb = 50                # memory for pages cached on demand (LRU); build-time pages are not counted
body_limit_mb = 8                 # largest request body (actions, API routes, uploads), 413 above
streaming = true                  # stream dynamic pages with Suspense; false renders with renderToString
# user agents (regex, case-insensitive) that get complete pages; the default:
bots = '(bot|crawler|spider|crawling)\b|slurp|mediapartners|facebookexternalhit|facebookcatalog|embedly|quora link preview|outbrain|pinterest|vkshare|w3c_validator|whatsapp|skypeuripreview|bingpreview|ia_archiver|yandex|baiduspider|lighthouse|google-inspectiontool'
fetch_allow = []                  # hosts server-side fetch may reach; empty = any host with public addresses only
fetch_timeout_secs = 10           # time limit of one server-side fetch
function_source = true            # keep function source for Function.prototype.toString; false saves ~2.5 MB per worker

[build]
minify = true
sourcemap = false                 # client source maps in production
prerender = true                  # prerender static routes and generateStaticParams paths
aliases = { "@ui" = "./components/ui" }
define = { "__API_VERSION__" = "\"2\"" }
base_path = "/docs"               # serve the app under a path prefix
trailing_slash = false            # true: /about/ is canonical, the other form redirects with 308
export_dir = "out"                # output of `volt export`, a relative path inside the project
rsc = false                       # experimental: App Router pages as React Server Components

[seo]
sitemap = true
robots = true
llms = true
disallow = ["/admin"]

[images]
optimize = true
concurrency = 0                   # parallel resize jobs, 0 = number of CPUs
formats = ["image/webp"]          # by preference, negotiated with Accept; add "image/avif"
device_sizes = [640, 750, 828, 1080, 1200, 1920, 2048, 3840]
image_sizes = [16, 32, 48, 64, 96, 128, 256, 384]
qualities = [75]                  # the only `q` values /_volt/image accepts
minimum_cache_ttl = 14400         # seconds a remote original is reused
dangerously_allow_svg = false     # serve SVG through /_volt/image
dangerously_allow_local_ip = false  # let remote hosts resolve to private addresses
content_security_policy = "script-src 'none'; frame-src 'none'; sandbox;"
content_disposition_type = "inline"  # or "attachment"
max_pixels = 50000000             # larger sources are refused before decoding
max_dimension = 16384

[[images.remote_patterns]]        # remote URLs the optimizer may fetch
protocol = "https"
hostname = "**.example.com"
pathname = "/media/**"

[i18n]
locales = ["en", "de"]            # locale-prefixed routing; empty or absent disables it
default_locale = "en"             # served without a prefix; the first locale when omitted
locale_detection = true           # redirect `/` by the locale cookie or Accept-Language

[headers]
"Strict-Transport-Security" = "max-age=63072000; includeSubDomains; preload"

[[redirects]]
source = "/old-blog/[slug]"
destination = "/blog/[slug]"
permanent = true
locale = true                     # with [i18n]: also match below locale prefixes (false: full path only)

[[rewrites]]
source = "/docs"
destination = "/docs/introduction"
```

Unknown keys are rejected, so typos fail loudly.

`[images]` is described in [Styling and assets](styling.md#images). `device_sizes`, `image_sizes` and `qualities` are inlined into the client bundle, so `<Image>` and `/_volt/image` always agree on the accepted widths and qualities; an unknown format, a width outside 1 to 10000, a quality outside 1 to 100, an empty `qualities` list or a remote pattern with another protocol than `http` or `https` fails the build and the server start.

`[server] streaming` and `bots` are described in [Loading UI and streaming](routing.md#loading-ui-and-streaming). The default `bots` pattern above covers the common search engine crawlers and link-preview fetchers (Googlebot, Bingbot, Slurp, facebookexternalhit, Twitterbot, Slackbot, WhatsApp, Lighthouse and others). Setting `bots` replaces it rather than adding to it, so extend the default when you only need one more agent; an empty string streams to every client. An invalid pattern fails `volt build` and the server start.

`function_source` keeps the source text of the server bundle's functions in each worker, so `String(fn)` and `fn.toString()` return the code during SSR, as in Node. Libraries such as `next-themes` build inline scripts that way. QuickJS keeps a copy of that text per function, about 2.5 MB per worker (11 MB for four workers under load, which is what 0.0.4 and earlier used too); set it to `false` to save that memory when no server code stringifies functions, and `toString` then returns `[native code]`.

`fetch_allow` and `fetch_timeout_secs` govern `fetch` in route handlers, middleware and server rendering, see [fetch on the server](data.md#fetch-on-the-server). Entries are host names (`api.example.com`), wildcards for subdomains (`*.example.com`), a host with a port (`localhost:4000`) or `*`; a listed host may resolve to private addresses, the default empty list only reaches public ones.

`base_path` and `trailing_slash` are applied to routing, links, assets, redirects, the sitemap and `volt export`; see [static generation](static-generation.md#base-path-and-trailing-slashes). Redirect and rewrite sources and destinations are written without the base path.

`[i18n]` serves the default locale unprefixed and every other locale under `/<locale>/...`; see [internationalized routing](i18n.md). `default_locale` must be one of `locales`, and no locale may be listed twice (case-insensitively). Rewrites apply to the path below the locale prefix. Redirects match below every locale prefix and keep the locale in the destination; `locale = false` on a rule matches the full path instead. Without `[i18n]`, `[site] language` is the locale reported by `useLocale()` and `ctx.locale()`.

## Environment variables

| Variable | Effect |
| --- | --- |
| `PORT`, `HOST` | override `server.port` and `server.host` |
| `VOLT_SITE_URL` | overrides `site.url` |
| `VOLT_SECRET` | key material (32+ bytes) for [signed and private cookies](data.md#signed-and-private-cookies); `App::secret` sets it in code. Without it `volt dev` uses a random key per process and production refuses to set such cookies |
| `VOLT_ROOT` | project directory for the server binary |
| `VOLT_OUT_DIR` | build directory, default `.volt` |
| `VOLT_PUBLIC_*`, `NEXT_PUBLIC_*` | inlined into client code as `process.env.NAME`; in the browser any other `process.env.NAME`, an unset public variable included, is `undefined` |

`.env`, `.env.local`, `.env.development`, `.env.production` and their `.local` variants are loaded in the Next.js order. Variables that are already set win.

## TypeScript

`tsconfig.json` in the templates maps `@/*` to the project root and `@volt/api` to the generated client, and loads `volt-rs/env` for asset import types. The bundler reads the same `paths`.

## Default response headers

Every response carries `X-Content-Type-Options: nosniff`, `Referrer-Policy: strict-origin-when-cross-origin` and `X-Frame-Options: SAMEORIGIN`. Headers in `[headers]` are added on top.
