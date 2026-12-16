# {{name}}

An online store on [volt.rs](https://github.com/redstone-md/volt.rs): catalog, cart, checkout with payments, several warehouses with stock per warehouse, an admin panel and a data exchange protocol. Accounts, OAuth and the database layer come from the `fullstack` template.

```bash
npm run dev
```

The first start seeds two warehouses, a category tree and 24 products. Sign up: the first account is the admin. The store admin is at `/admin/store`.

| Feature | Where |
| --- | --- |
| Catalog: category tree, filters and sorting in the query string, search over title, brand and SKU | `app/(site)/catalog`, `server/modules/store/catalog` |
| Product page with variants and live stock per warehouse | `app/(site)/products/[slug]`, `components/store/add-to-cart.tsx` |
| Cart in the cache (Redis when `REDIS_URL` is set), merged into the account on sign-in | `server/modules/store/cart` |
| Checkout: stock reserved across warehouses by priority, order snapshot, payment start | `server/modules/store/orders/application/checkout.rs`, `inventory/domain/allocation.rs` |
| Payments: Stripe Checkout, YooKassa, cash on delivery; one webhook route | `server/modules/store/payments` |
| Unpaid online orders cancelled after a timeout, stock released | `expire_unpaid_orders` in `server/modules/store/mod.rs` |
| Admin: overview, products and variants, categories, warehouses, stock moves, movement ledger, orders, API keys | `app/admin/*`, `components/admin` |
| Exchange protocol: JSON import API and CommerceML 2 for 1C | `server/modules/store/exchange`, `/admin/exchange` |
| SQLite, PostgreSQL, MySQL (SeaORM) or MongoDB, picked by `DATABASE_URL` | `infrastructure/sql` and `infrastructure/mongo.rs` in every domain |

## Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `STORE_CURRENCY` | `USD` | ISO 4217 code of prices |
| `ORDER_PAYMENT_TIMEOUT_MINUTES` | `30` | Unpaid online orders are cancelled after this |
| `STRIPE_SECRET_KEY`, `STRIPE_WEBHOOK_SECRET` | unset | Turn on Stripe; webhook URL `/api/payments/webhook/stripe` |
| `YOOKASSA_SHOP_ID`, `YOOKASSA_SECRET_KEY` | unset | Turn on YooKassa; webhook URL `/api/payments/webhook/yookassa` |
| `PAYMENTS_COD` | `true` | Offer cash on delivery |
| `STORE_SEED` | `true` | Seed demo data into an empty database |
| `STORE_EXCHANGE_DIR` | `data/exchange` | Where 1C uploads wait to be imported |

Database, Redis, OAuth and mail settings are listed in `.env.example`.

## Data exchange

Create a key at `/admin/exchange`, then:

```bash
curl -X PUT http://localhost:3000/api/exchange/v1/products \
  -H "Authorization: Bearer $KEY" -H "Content-Type: application/json" \
  -d '[{"externalId":"A-1","title":"Linen shirt","brand":"Acme","variants":[{"sku":"A-1-M","title":"M","price":4900}]}]'

curl -X PUT http://localhost:3000/api/exchange/v1/stock \
  -H "Authorization: Bearer $KEY" -H "Content-Type: application/json" \
  -d '[{"sku":"A-1-M","warehouse":"MAIN","onHand":12}]'
```

Every call answers `{ created, updated, skipped, errors }`. For 1C, enter `/api/exchange/1c` as the site address and an API key as the password.

## Production

```bash
npm run build
VOLT_SECRET="$(openssl rand -base64 48)" DATABASE_URL=postgres://… npm run start
```
