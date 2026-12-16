# {{name}}

A [volt.rs](https://github.com/redstone-md/volt.rs) app with complete accounts: email and password, GitHub, Google and Discord sign-in, email verification, password reset, sessions per device, a settings page and an admin area. It runs on SQLite, PostgreSQL, MySQL or MongoDB, with sessions and rate limits in memory or Redis.

```bash
npm run dev
```

With no configuration it uses a SQLite file in `data/` and prints emails to the log. The first account you create is the admin.

## Configuration

Copy `.env.example` to `.env.local` and set what you use. `volt dev` and `volt start` load it.

| Variable | Purpose |
| --- | --- |
| `DATABASE_URL` | `sqlite://…`, `postgres://…`, `mysql://…` or `mongodb://…`. The matching cargo feature must be compiled in. |
| `REDIS_URL` | Sessions and rate limits in Redis (needs the `redis` feature). |
| `VOLT_SECRET` | 32+ random bytes that encrypt the session cookie; required in production. |
| `APP_URL` | Public origin, used in OAuth callbacks and email links. |
| `GITHUB_CLIENT_ID`, `GOOGLE_…`, `DISCORD_…` | OAuth apps; a provider appears once both of its variables are set. Callback: `$APP_URL/auth/<provider>/callback`. |
| `SMTP_URL`, `MAIL_FROM` | Outgoing email, for example `smtps://user:password@smtp.example.com:465`. |
| `TRUST_PROXY` | Read client addresses from `X-Forwarded-For` for rate limits. |

The drivers are cargo features. `default` in `Cargo.toml` holds the ones chosen with `--db` and `--cache` at creation; add more to switch with only a URL. `compose.yaml` starts local PostgreSQL, MySQL, MongoDB and Redis: `docker compose up -d postgres redis`.

Tables are created by SeaORM migrations at start; MongoDB gets its indexes instead.

## Structure

```
server/
  main.rs        starts the app
  modules.rs     the list of feature modules: add yours here
  app/           Module trait, Services (config, db, cache, mailer), bootstrap, errors
  config.rs      settings from the environment
  db/            Database: SeaORM connection or MongoDB, migrations, schema helpers
  cache/         Cache: in-memory (moka) or Redis, with rate-limit counters
  mail/          Mailer: SMTP through lettre, or the log
  auth/          the accounts module
    domain/          records and repository traits
    application/     use cases: accounts, sessions, recovery, OAuth linking
    infrastructure/  SQL, MongoDB and Redis implementations of the repositories
    oauth/           providers with PKCE and the /auth/<provider> routes
    presentation/    loaders, actions, guards and rate limits
app/             pages: (site) public, (auth) sign-in, (app) signed-in, admin
components/      site, auth, app shell, forms and settings components; ui/ is shadcn/ui
lib/nav.ts       header, sidebar and admin links
```

Each feature is a `Module` (`server/app/module.rs`) with its own migrations or indexes and its own loaders and actions. To add one, copy the layout of `server/auth`, implement `Module`, and list it in `server/modules.rs`. Guards for your loaders and actions are in `server/auth/presentation/guards.rs`: `#[loader("/x", guard = signed_in)]`, then `current_user(&ctx)?`.

## Interface

Pages use Tailwind CSS v4, [shadcn/ui](https://ui.shadcn.com) and animated components from [React Bits](https://reactbits.dev). React Bits is licensed MIT with the Commons Clause, which allows using its components in your product but not reselling them as components, so they are not shipped in this template: `npm run ui` downloads them into `components/` (scaffolding runs it once). Add more with `npx shadcn add @react-bits/<Name>-TS-TW`, or components from [21st.dev](https://21st.dev) and [Magic UI](https://magicui.design) the same way.

Animations marked `data-motion="decorative"` are hidden for visitors who ask for reduced motion.

## Production

```bash
npm run build
VOLT_SECRET="$(openssl rand -base64 48)" DATABASE_URL=postgres://… npm run start
```
