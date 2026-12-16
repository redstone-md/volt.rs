# The store template

`store` is an online store built on the [`fullstack`](./getting-started.md#create-an-app) template. It keeps accounts, OAuth, the database and cache layers and the admin shell from `fullstack`, and adds a catalog, a cart, checkout and payments, orders, several warehouses and a data exchange protocol.

```bash
npm create volt-rs@latest shop -- --template store
volt new shop --template store --db postgres --cache redis
```

The first start seeds two warehouses, a category tree and 24 products. The first account that signs up is the admin; the store admin is at `/admin/store`.

## How it is built

The store is one module of the app. `server/modules.rs` lists it next to the auth module, so it adds its migrations, MongoDB indexes, state, start hook and background task without changing `main.rs`:

```rust
pub fn modules() -> Vec<Box<dyn Module>> {
    vec![Box::new(crate::auth::AuthModule), Box::new(store::StoreModule)]
}
```

`server/modules/store` is split by domain: `catalog`, `inventory`, `cart`, `orders`, `payments` and `exchange`, plus `admin` (the overview), `seed` and `shared`. Each domain has the same layers:

| Layer | Holds |
| --- | --- |
| `domain` | Records, rules (status changes, stock allocation) and repository traits |
| `application` | Services that the routes call: `CatalogService`, `InventoryService`, `CheckoutService`, `OrderService`, `ImportService` |
| `infrastructure` | `sql` (SeaORM entities and migrations for SQLite, PostgreSQL and MySQL) and `mongo.rs` |
| `presentation` | Loaders, actions and API routes |

`wiring.rs` picks the repository implementations for the database in `DATABASE_URL` and registers the services as app state.

Money is stored as an integer number of minor units (cents) in one currency, `STORE_CURRENCY`. Ids are UUID v7, so they sort by creation in every database.

## Stock and warehouses

Each variant has a stock level per warehouse: units on hand and units reserved. Checkout reserves units in a transaction, taking them from warehouses in priority order and splitting a line across warehouses when one does not hold enough. The order keeps these allocations, so later steps act on the same warehouses:

| Order step | Stock |
| --- | --- |
| Placed | Reserved |
| Shipped | Reserved units leave on-hand stock |
| Cancelled, expired or refunded before shipping | Reservation released |

Every change is written to a movement ledger, shown on `/admin/inventory`. Online payments that are not completed within `ORDER_PAYMENT_TIMEOUT_MINUTES` are cancelled by a background task, which gives their stock back.

## Payments

Providers implement one trait: start a payment, verify a webhook, refund. The template has three:

| Provider | Turned on by | Webhook |
| --- | --- | --- |
| Stripe Checkout | `STRIPE_SECRET_KEY`, `STRIPE_WEBHOOK_SECRET` | `/api/payments/webhook/stripe`, signature checked with the webhook secret |
| YooKassa | `YOOKASSA_SHOP_ID`, `YOOKASSA_SECRET_KEY` | `/api/payments/webhook/yookassa`, the payment is fetched back from the API before it is trusted |
| Cash on delivery | `PAYMENTS_COD` (on by default) | none |

Webhooks are idempotent: a repeated notification changes nothing, and a payment whose amount differs from the order is logged and left unpaid. Refunding an order from the admin asks the provider to return the money.

## Filling the database

Create an API key at `/admin/exchange`. Keys look like `vsk_<prefix>_<secret>`; only a SHA-256 hash is stored, and the full key is shown once.

### JSON API

Each endpoint takes an array of at most 1000 records and answers `{ created, updated, skipped, errors }`. Records are matched by `externalId` (categories, products, warehouses) or by `sku` (variants, stock, prices), so sending the same data twice updates it.

| Method and path | Records |
| --- | --- |
| `PUT /api/exchange/v1/categories` | `{ externalId, name, parentExternalId?, slug? }` |
| `PUT /api/exchange/v1/products` | `{ externalId, title, categoryExternalId?, brand?, description?, images?, attributes?, status?, variants: [{ sku, externalId?, title?, price, compareAtPrice? }] }` |
| `PUT /api/exchange/v1/warehouses` | `{ externalId, code, name, address?, priority? }` |
| `PUT /api/exchange/v1/stock` | `{ sku, warehouse, onHand }`; `warehouse` is a code or an external id |
| `PUT /api/exchange/v1/prices` | `{ sku, price, compareAtPrice? }` |
| `GET /api/exchange/v1/orders?since=<unix>&page=<n>` | Orders changed since `since`, for an ERP to pick up |

```bash
curl -X PUT http://localhost:3000/api/exchange/v1/stock \
  -H "Authorization: Bearer $KEY" -H "Content-Type: application/json" \
  -d '[{"sku":"A-1-M","warehouse":"MAIN","onHand":12}]'
```

### 1C (CommerceML 2)

In the 1C exchange settings, enter `https://<your site>/api/exchange/1c` as the address, any user name, and an API key as the password. The endpoint follows the standard protocol:

| Mode | Does |
| --- | --- |
| `checkauth` | Checks the key and starts a one-hour session cookie |
| `init` | Answers `zip=no` and the largest file size |
| `file` | Stores an uploaded file in `STORE_EXCHANGE_DIR` |
| `import` | Imports `import.xml` (groups and products) or `offers.xml` (warehouses, prices and stock) |
| `sale` / `query`, `success` | Sends orders as a CommerceML document |

Offers match products by their 1C id, and variants by their 1C id or SKU, so a catalog first filled by the seed or the JSON API can be taken over by 1C.

## Tests

`node e2e/run.mjs template:store` scaffolds the template, builds it and runs `e2e/template-store.test.js`: browsing a category with a brand filter, creating an API key, importing stock through the JSON API, a guest checkout with cash on delivery, the reservation split across two warehouses, and the order export.
