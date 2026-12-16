# Getting started

## Requirements

- Node.js 18 or newer (for npm packages and Tailwind CSS)
- Rust 1.88 or newer, only if the app has a Rust server (every template but `web`; `blog` needs 1.91 for share images)

## Create an app

```bash
npm create volt-rs@latest my-app
```

The scaffolder picks the `default` template (React + Rust server) when `cargo` is installed and the `web` template (React only) otherwise. Choose explicitly with `--template <name>` (`--web` for `--template web`), and skip the dependency install with `--no-install`. npm needs `--` before the options:

```bash
npm create volt-rs@latest my-app -- --template web
```

| Template | What it shows |
| --- | --- |
| `default` | Todo list: a Rust loader, server actions and forms that work without JavaScript, shadcn/ui. |
| `web` | The same pages without a Rust server, for static sites and route handlers. |
| `blog` | Posts prerendered with `generateStaticParams`, `generateMetadata`, Open Graph images and an icon drawn with `ImageResponse`, `app/sitemap.ts`, `app/robots.ts`, an RSS feed built once (`force-static` route handler) and a like counter served by a Rust action and API route. |
| `auth` | Sign-up and sign-in actions with field errors (`useActionState`), Argon2 password hashing, server-side sessions in a private cookie, `signed_in` and `admin` guards, `middleware.ts` redirecting to sign-in, and `unauthorized.tsx` / `forbidden.tsx` for pages a guard refuses. |
| `dashboard` | Admin shell with a sidebar, KPI cards and an SVG revenue chart from a Rust loader, an orders table whose filters, search and pages live in the query string (`ctx.query()`), `loading.tsx`, and status changes through a Rust action with revalidation. Rust enums become TypeScript string unions. |
| `fullstack` | Accounts for a real product: email and password with Argon2, GitHub, Google and Discord sign-in with PKCE, email verification and password reset over SMTP, sessions per device, settings and an admin area with roles. Data in SQLite, PostgreSQL or MySQL (SeaORM with migrations) or MongoDB; sessions and rate limits in memory or Redis. Landing and auth pages use React Bits. |
| `saas` | `fullstack` plus teams with owner, admin and member roles, email invitations, plans with seat limits, Stripe Checkout, the customer portal and signed webhooks, and a landing page with pricing, testimonials and FAQ. |
| `store` | An online store on the `fullstack` template: category tree, filters and search, cart, checkout with Stripe, YooKassa or cash on delivery, orders, several warehouses with stock reserved at checkout, a full admin panel, and a JSON API and CommerceML (1C) exchange for filling the database. See [the store template](./store.md). |

`blog`, `auth` and `dashboard` are built on `default`: Tailwind CSS v4, shadcn/ui, the same components, styles and `AGENTS.md`. `fullstack` is built on `default`, and `saas` and `store` on `fullstack`.

`fullstack`, `saas` and `store` take the database and cache at creation; each is a cargo feature, and `DATABASE_URL` and `REDIS_URL` pick one at start, so you can switch later:

```bash
npm create volt-rs@latest my-app -- --template saas --db postgres --cache redis
volt new my-app --template fullstack --db mongodb
```

`--db` is `sqlite` (default), `postgres`, `mysql` or `mongodb`; `--cache` is `memory` (default) or `redis`. After installing, they run `npm run ui`, which downloads their [React Bits](https://reactbits.dev) and [Magic UI](https://magicui.design) components with the shadcn CLI: React Bits' licence (MIT with the Commons Clause) allows using them in an app but not redistributing them as a template. See the generated `README.md` for configuration, OAuth apps and Stripe.

The `volt` binary can also scaffold. `volt new` always uses the `default` template unless `--template` names another:

```bash
cargo install voltrs-cli
volt new my-app
```

The `volt` command inside a project comes from the `volt-rs` npm package, which installs a prebuilt binary for Linux (x64, arm64), macOS (x64, arm64) and Windows (x64). On other platforms install it with `cargo install voltrs-cli`; see [CLI](./cli.md).

## Run it

```bash
cd my-app
npm run dev
```

Open http://localhost:3000. Edit `app/page.tsx` and the change appears in place, with the page state kept (React Fast Refresh). Edit `server/main.rs` and the server recompiles, the typed client in `@volt/api` is regenerated and the page reloads.

## Project structure

```
my-app/
├── app/                 routes: page.tsx, layout.tsx, loading.tsx, error.tsx, not-found.tsx
│   ├── globals.css      Tailwind CSS and theme variables
│   ├── layout.tsx       root layout: <html> and <body>
│   └── page.tsx         /
├── components/ui/       shadcn/ui components
├── lib/utils.ts         cn() helper
├── public/              static files served at /
├── server/main.rs       Rust loaders, actions, API routes
├── AGENTS.md            instructions for coding agents
├── Cargo.toml           Rust server crate
├── components.json      shadcn/ui configuration
├── package.json
├── tsconfig.json        `@/*` and `@volt/api` path aliases
├── volt.toml            configuration
└── .volt/               build output (generated)
```

## Build for production

```bash
npm run build
npm run start
```

`volt build` compiles the Rust server in release mode, bundles and minifies the client, compiles Tailwind CSS, prerenders static pages and precompresses assets with Brotli and gzip. `volt start` runs the server binary against that build.

Next: [Routing](./routing.md), [Data and server actions](./data.md).
