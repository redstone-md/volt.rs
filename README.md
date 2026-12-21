<p align="center">
  <img src="https://raw.githubusercontent.com/redstone-md/volt.rs/main/assets/banner.jpg" alt="volt.rs: React on a Rust server" width="100%">
</p>

<p align="center">
  <a href="https://github.com/redstone-md/volt.rs/actions/workflows/ci.yml"><img src="https://github.com/redstone-md/volt.rs/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://crates.io/crates/voltrs"><img src="https://img.shields.io/crates/v/voltrs.svg" alt="crates.io"></a>
  <a href="https://www.npmjs.com/package/volt-rs"><img src="https://img.shields.io/npm/v/volt-rs.svg" alt="npm"></a>
  <a href="./LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT"></a>
</p>

<p align="center"><b>English</b> · <a href="README.ru.md">Русский</a></p>

**volt.rs** is a React framework with a Rust server. You write pages exactly like in the Next.js App Router: `app/` directory, layouts, `Link`, `useRouter`, the metadata API, Tailwind CSS and shadcn/ui, or with the Pages Router (`pages/`, `getServerSideProps`, `next/router`). The server, the loaders and the server actions are Rust. React is rendered on the server inside an embedded JavaScript engine, so production needs a single native binary and no Node.js.

```bash
npm create volt-rs@latest my-app
cd my-app && npm run dev
```

Starter templates: `default` (todos with Rust actions), `web` (no Rust), `blog` (prerendered posts, Open Graph images, RSS), `auth` (sign-in, sessions, guards, middleware), `dashboard` (admin shell, chart, filtered tables), `fullstack` (email and OAuth accounts, admin area, on SQLite, PostgreSQL, MySQL or MongoDB with optional Redis) and `saas` (teams, invitations, Stripe billing, landing with pricing), all with Tailwind CSS and shadcn/ui; the last two use React Bits components. Pick one with `npm create volt-rs@latest my-app -- --template auth`; see [Getting started](https://github.com/redstone-md/volt.rs/blob/main/docs/getting-started.md#create-an-app).

The `store` template is a full online store on top of `fullstack`: catalog, cart, checkout with Stripe, YooKassa or cash on delivery, several warehouses, an admin panel and a JSON and 1C (CommerceML) exchange; see [the store template](https://github.com/redstone-md/volt.rs/blob/main/docs/store.md).

## Contents

- [Why](#why)
- [What it looks like](#what-it-looks-like)
- [Features](#features)
- [How it works](#how-it-works)
- [Documentation](#documentation)
- [Status](#status)
- [Contributing](#contributing)
- [License](#license)

## Why

Same app (shadcn/ui + Tailwind todo list with server actions), same machine (4 vCPU), `oha -c 64 -z 10s`:

| | **volt.rs 0.0.7** | Next.js 16.5 |
| --- | ---: | ---: |
| Dynamic SSR page | **1,304 req/s** · p50 49 ms | 328 req/s · p50 196 ms |
| Static page | **38,275 req/s** · p50 1.6 ms | 1,962 req/s · p50 31 ms |
| Memory, idle | **20 MB** | 95 MB |
| Memory, under load | **47 MB** | 276 MB |
| Memory, peak at 256 connections | **56 MB** | 367 MB |
| Cold start to first response | **51 ms** | 494 ms |
| Production build | **1.2 s** | 5.7 s |
| Runtime to deploy | one 12 MB binary + assets | Node.js + `node_modules` |

`next start` runs as a single Node.js process with default settings; volt renders on an elastic pool of QuickJS workers: one when idle, up to one per core (at most 4 by default) under load. Benchmarks are in [`docs/benchmarks.md`](https://github.com/redstone-md/volt.rs/blob/main/docs/benchmarks.md) with the exact setup so you can reproduce them, along with runs under tight memory and CPU limits.

## What it looks like

```rust
// server/main.rs
use voltrs::prelude::*;

#[model]
struct Todo { id: u32, title: String, done: bool }

#[model]
struct NewTodo { title: String }

#[loader("/")]
async fn home(ctx: Ctx) -> Result<Vec<Todo>> {
    ctx.state::<Db>().todos().await
}

#[action]
async fn add_todo(ctx: Ctx, input: NewTodo) -> Result<Todo> {
    if input.title.trim().is_empty() {
        return Err(Error::bad_request("title is required"));
    }
    ctx.state::<Db>().insert(input.title).await
}

fn main() {
    App::new().state(Db::open()).run();
}
```

```tsx
// app/page.tsx
import { addTodo, type PageProps } from "@volt/api";
import Form from "volt-rs/form";

export const metadata = { title: "Todos" };

export default function Home({ data }: PageProps<"/">) {
  return (
    <main>
      <Form action={addTodo}>
        <input name="title" required />
        <button>Add</button>
      </Form>
      <ul>{data.map((todo) => <li key={todo.id}>{todo.title}</li>)}</ul>
    </main>
  );
}
```

`@volt/api` is generated from the Rust code: `Todo` and `NewTodo` become TypeScript interfaces, `add_todo` becomes a typed `addTodo` function, and `PageProps<"/">` knows the loader returns `Todo[]`. Change a Rust struct and TypeScript tells you what broke.

## Features

- **App Router conventions**: `page`, `layout`, `loading`, `error`, `global-error`, `not-found` (nested too), `forbidden` and `unauthorized` (`forbidden()`, `unauthorized()`), `template`; `[slug]`, `[...slug]`, `[[...slug]]`, `(groups)`, `_private` folders; parallel routes (`@slot`, `default`) and intercepting routes (`(.)`, `(..)`, `(...)`) for modals; `export const dynamic` (`force-static`, `force-dynamic`, `error`); `useSelectedLayoutSegment(s)` and `useServerInsertedHTML`.
- **Pages Router** next to it: `pages/`, `_app`, `_document`, `404`, `getServerSideProps`, `getStaticProps`, `getStaticPaths` and `next/router` with router events.
- **Server-side rendering** of React 19 with hydration, then client-side navigation with prefetching, scroll restoration and per-route code splitting.
- **Streaming SSR**: the shell goes out first and each `<Suspense>` boundary (`use(promise)`, `lazy`, `next/dynamic`) streams in as it resolves; crawlers get the complete page. `loading.tsx` shows instantly on client navigation.
- **Rust loaders, server actions and API routes** with a generated, fully typed TypeScript client.
- **Next.js route handlers and middleware**: `app/**/route.ts` (`GET`, `POST`, ... with `NextRequest` / `NextResponse`, JSON, binary and streamed bodies such as server-sent events, `force-static` prerendering) and `middleware.ts` with `next()`, `redirect()`, `rewrite()` and `config.matcher` (`has` / `missing` included) run in QuickJS, with a server-side `fetch` limited by `[server] fetch_allow`.
- **Forms that work without JavaScript**: `<Form action={...}>` posts natively (multipart, so file uploads too) and upgrades to in-place submission with pending state, `useFormStatus` and `useActionState`.
- **File uploads and validation**: `File` fields in `#[model]` inputs, `ctx.multipart()` in API routes, `Error::validation` field errors, and `ctx.revalidate_path` to refresh cached pages and client route data after a mutation.
- **Metadata API** (`metadata`, `generateMetadata`, `viewport`, Open Graph, Twitter, robots, alternates, verification), JSON-LD, automatic `sitemap.xml`, `robots.txt` and `llms.txt`.
- **Metadata files**: `favicon.ico`, `icon.*`, `apple-icon.*`, `opengraph-image.*` (with `.alt.txt`), `twitter-image.*`, `manifest.json`, `robots.txt` and `sitemap.xml` in any segment are served and linked from the head with sizes; `app/sitemap.ts`, `app/robots.ts` and `app/manifest.ts` generate them in code, cached with `revalidate`.
- **Next.js imports work**: `next/link`, `next/navigation`, `next/router`, `next/document`, `next/app`, `next/image`, `next/script`, `next/head`, `next/form`, `next/dynamic`, `next/cache`, `next/server` (`NextRequest`, `NextResponse`, `connection`, `after`), `next/headers` (`headers()`, `cookies()`), `next/og` (`ImageResponse`), `node:async_hooks` (`AsyncLocalStorage`), `next/web-vitals` (`useReportWebVitals`), `next/font/google`, `next/font/local`.
- **Tailwind CSS v4 and shadcn/ui** out of the box; `npx shadcn add` works.
- **CSS Modules, Sass/SCSS and PostCSS**: `*.module.css` / `*.module.scss` with scoped class names, Sass compiled in Rust, Lightning CSS for `@import` inlining, `url()` assets, vendor prefixes and minification.
- **Fonts**: `next/font/google` and `next/font/local` compatible loaders; Google Fonts are downloaded at build time and self-hosted, with preloading.
- **Images**: `<Image>` with the `next/image` props (`fill`, `sizes`, `quality`, `priority`, `placeholder="blur"`, `loader`, `overrideSrc`, ...), on-demand resizing to AVIF or WebP negotiated by `Accept`, allowlisted remote images, build-time blur placeholders for static imports, and limits against SVG scripts and decompression bombs.
- **Static prerendering** with `generateStaticParams`, `dynamicParams` and `getStaticPaths`, incremental static regeneration (stale-while-revalidate), on-demand `revalidate_path`, and **static export** (`volt export`) for any static host.
- **Internationalized routing**: `[i18n] locales` with unprefixed default locale, `/de/...` prefixes, `Accept-Language` and cookie detection, `useLocale()`, `<Link locale>`, `ctx.locale()` in Rust, automatic `hreflang` tags and localized sitemaps.
- `base_path` and `trailing_slash`, Brotli and gzip precompression, immutable asset caching, security headers, redirects and rewrites.
- **Dev server** with React Fast Refresh (state-preserving component updates), CSS hot swap, Rust recompilation and an in-browser error overlay that keeps the page running.
- **Instructions for coding agents** in every generated project (`AGENTS.md`) and [`llms.txt`](https://github.com/redstone-md/volt.rs/blob/main/llms.txt) for the framework itself.

## How it works

`volt build` bundles the app twice with [rolldown](https://rolldown.rs): an ESM build for browsers split per route, and a single-file build that the Rust server evaluates in [QuickJS](https://github.com/quickjs-ng/quickjs) workers. A request is routed by [hyper](https://hyper.rs), the Rust loader runs, React renders the page to HTML in a worker, and the browser hydrates the same tree. Navigations fetch only the loader's JSON and the route's chunk. Details in [docs/architecture.md](https://github.com/redstone-md/volt.rs/blob/main/docs/architecture.md).

## Documentation

- [Getting started](https://github.com/redstone-md/volt.rs/blob/main/docs/getting-started.md)
- [Routing](https://github.com/redstone-md/volt.rs/blob/main/docs/routing.md)
- [Pages Router](https://github.com/redstone-md/volt.rs/blob/main/docs/pages-router.md)
- [Data: loaders, actions, API routes, route handlers](https://github.com/redstone-md/volt.rs/blob/main/docs/data.md)
- [Metadata and SEO](https://github.com/redstone-md/volt.rs/blob/main/docs/metadata-seo.md)
- [Styling and assets](https://github.com/redstone-md/volt.rs/blob/main/docs/styling.md)
- [React Server Components (experimental)](https://github.com/redstone-md/volt.rs/blob/main/docs/server-components.md)
- [Static generation, ISR and export](https://github.com/redstone-md/volt.rs/blob/main/docs/static-generation.md)
- [Internationalized routing](https://github.com/redstone-md/volt.rs/blob/main/docs/i18n.md)
- [Configuration](https://github.com/redstone-md/volt.rs/blob/main/docs/configuration.md)
- [Deployment](https://github.com/redstone-md/volt.rs/blob/main/docs/deployment.md)
- [Coming from Next.js](https://github.com/redstone-md/volt.rs/blob/main/docs/migrating-from-nextjs.md)
- [CLI](https://github.com/redstone-md/volt.rs/blob/main/docs/cli.md)
- [Architecture](https://github.com/redstone-md/volt.rs/blob/main/docs/architecture.md)
- [Benchmarks](https://github.com/redstone-md/volt.rs/blob/main/docs/benchmarks.md)

## Status

volt.rs is at 0.0.7. The core is usable: routing (App Router and Pages Router), SSR with streaming, hydration, navigation, actions, metadata, styling, static generation and builds are covered by end-to-end tests. React Server Components are experimental behind `[build] rsc = true`, without Server Actions yet. See [CHANGELOG.md](https://github.com/redstone-md/volt.rs/blob/main/CHANGELOG.md).

## Contributing

Issues and pull requests are welcome. Start with [CONTRIBUTING.md](https://github.com/redstone-md/volt.rs/blob/main/CONTRIBUTING.md) and [AGENTS.md](https://github.com/redstone-md/volt.rs/blob/main/AGENTS.md).

## License

[MIT](https://github.com/redstone-md/volt.rs/blob/main/LICENSE)
