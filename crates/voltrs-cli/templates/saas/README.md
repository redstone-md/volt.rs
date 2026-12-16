# {{name}}

A [volt.rs](https://github.com/redstone-md/volt.rs) SaaS starter: everything in the full-stack starter (accounts, OAuth, email links, sessions, admin area, any database) plus teams with roles and invitations, plans with seat limits, Stripe Checkout, the customer portal and webhooks, and a landing page with pricing.

```bash
npm run dev
```

With no configuration it uses a SQLite file in `data/`, prints emails to the log, and switches plans without Stripe so every page can be tried. The first account you create is the admin.

## Teams and plans

A user creates teams and becomes their owner. Owners and admins invite people by email; the link works for seven days and only for the account with that address, and the page also shows it for sharing by hand. Owners change the plan and delete the team; members can leave.

Plans are in `server/modules/billing/plans.rs`: name, display prices, seat limit and features. Members plus pending invitations may not exceed the plan's seats. The pricing page and the billing page read the same list.

## Stripe

1. Create a product per paid plan with a monthly and a yearly price, and put the price ids in `STRIPE_PRICE_<PLAN>_MONTHLY` and `STRIPE_PRICE_<PLAN>_YEARLY`.
2. Set `STRIPE_SECRET_KEY`.
3. Add a webhook endpoint at `$APP_URL/api/stripe/webhook` with `checkout.session.completed` and `customer.subscription.created`, `.updated` and `.deleted`, and set its signing secret in `STRIPE_WEBHOOK_SECRET`. Locally: `stripe listen --forward-to localhost:3000/api/stripe/webhook`.
4. Turn on the customer portal in the Stripe dashboard, with plan switching if you want owners to change plans there.

A team without a subscription goes to Checkout; a subscribed team goes to the portal. The webhook stores the plan, status and renewal date on the team; ended subscriptions fall back to the free plan. Without `STRIPE_SECRET_KEY`, debug builds switch plans directly and release builds refuse.

## Configuration

Copy `.env.example` to `.env.local`. Besides the Stripe variables above, it lists the database, Redis, OAuth and SMTP settings of the full-stack starter: `DATABASE_URL` (`sqlite://`, `postgres://`, `mysql://`, `mongodb://`), `REDIS_URL`, `VOLT_SECRET` (required in production), `APP_URL`, `GITHUB_`/`GOOGLE_`/`DISCORD_CLIENT_ID` and `_SECRET`, `SMTP_URL`, `MAIL_FROM`. The drivers are cargo features; `default` in `Cargo.toml` holds the ones chosen at creation. `compose.yaml` starts local databases.

## Structure

```
server/
  modules.rs          auth, teams and billing; add your modules here
  app/ config.rs db/ cache/ mail/   shared services (see the full-stack starter)
  auth/               accounts, sessions, OAuth, admin
  modules/teams/      domain, application (teams, invitations), infrastructure (SQL, MongoDB), presentation
  modules/billing/    plans, Stripe client, webhook handling, pricing and billing pages
app/
  (site)/             landing and pricing
  (app)/teams/        team list, members, billing
  (app)/invite/       accepting an invitation
components/landing/   hero, features, stats, testimonials, FAQ, call to action
components/billing/   plan cards, interval switch, plan button
components/teams/     members, invitations, invite form, team tabs
```

Each feature is a `Module` (`server/app/module.rs`) with its own migrations or MongoDB indexes, loaders and actions. Copy `server/modules/teams` to start a new one and list it in `server/modules.rs`.

## Interface

The landing page uses [React Bits](https://reactbits.dev) (Aurora, RotatingText, LogoLoop, SpotlightCard, CountUp, GradientText, StarBorder) and [Magic UI](https://magicui.design) (Marquee, BorderBeam) on Tailwind CSS v4 and shadcn/ui. React Bits is licensed MIT with the Commons Clause, so it is not shipped in this template: `npm run ui` downloads the components (scaffolding runs it once). Components from [21st.dev](https://21st.dev) install the same way with `npx shadcn add <url>`. The testimonials are samples; replace them.

## Production

```bash
npm run build
VOLT_SECRET="$(openssl rand -base64 48)" DATABASE_URL=postgres://… STRIPE_SECRET_KEY=… npm run start
```
