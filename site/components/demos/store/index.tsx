"use client";

import { useState } from "react";

import { DemoFrame, parsePath, type ServerEvent, useDemo } from "@/components/demo/kit";
import { accountEvents, AccountRoutes } from "../fullstack/index";
import { AppShell } from "../fullstack/shell";
import { type Accounts, seedAccounts } from "../fullstack/state";
import { allocate, type Line, type Order, PRODUCTS, seedStock, type Stock } from "./data";
import { Checkout, Inventory, OrderView } from "./orders";
import { Cart, Catalog, ProductPage } from "./shop";
import { StoreBar } from "./ui";

type S = { a: Accounts; cart: Line[]; stock: Stock; orders: Order[] };

function Routes({ full, s, set }: { full: string; s: S; set: (s: S) => void }) {
  const { go, log } = useDemo();
  const { path } = parsePath(full);
  const shared = AccountRoutes({ brand: "store-app", full, a: s.a, set: (a) => set({ ...s, a }) });
  if (shared) return shared;
  if (path.startsWith("/admin")) {
    return (
      <AppShell brand="store-app" a={s.a} nav={[["/admin/inventory", "Inventory"], ["/catalog", "Storefront"]]} onSignOut={() => { set({ ...s, a: { ...s.a, me: null } }); go("/"); }}>
        <Inventory stock={s.stock} orders={s.orders} />
      </AppShell>
    );
  }
  const count = s.cart.reduce((n, l) => n + l.qty, 0);
  let page;
  const product = PRODUCTS.find((p) => path === `/products/${p.slug}`);
  const order = s.orders.find((o) => path === `/orders/${o.number}`);
  if (product) {
    page = <ProductPage key={product.slug} p={product} stock={s.stock} onAdd={(l) => {
      const i = s.cart.findIndex((x) => x.slug === l.slug && x.variant === l.variant);
      set({ ...s, cart: i < 0 ? [...s.cart, l] : s.cart.map((x, n) => (n === i ? { ...x, qty: x.qty + 1 } : x)) });
      log({ kind: "action", name: "add_to_cart", detail: `${l.slug} (${l.variant}), cart kept in the cache`, file: "server/modules/store/cart" });
    }} />;
  } else if (path === "/cart") {
    page = <Cart cart={s.cart} setCart={(cart) => set({ ...s, cart })} />;
  } else if (path === "/checkout") {
    page = <Checkout cart={s.cart} place={(f) => {
      const stock: Stock = JSON.parse(JSON.stringify(s.stock));
      const lines: Order["lines"] = [];
      for (const l of s.cart) {
        const from = allocate(stock, l.slug, l.qty);
        const p = PRODUCTS.find((x) => x.slug === l.slug)!;
        if (!from) {
          log({ kind: "action", name: "place_order", detail: `refused: not enough ${p.title} in stock`, file: "server/modules/store/orders/application/checkout.rs" });
          return `Only ${Object.values(stock[l.slug]).reduce((a, b) => a + b, 0)} ${p.title} left. Lower the quantity in the cart.`;
        }
        for (const x of from) stock[l.slug][x.from] -= x.qty;
        lines.push({ ...l, cents: p.cents, from });
      }
      const number = Math.random().toString(16).slice(2, 10).toUpperCase();
      set({ ...s, cart: [], stock, orders: [{ number, ...f, lines, status: f.payment === "cod" ? "confirmed" : "awaiting payment" }, ...s.orders] });
      log(
        { kind: "action", name: "place_order", detail: `stock reserved by warehouse priority in one transaction`, file: "server/modules/store/orders/application/checkout.rs" },
        ...(f.payment === "cod" ? [] : [{ kind: "api" as const, name: `${f.payment} payment started`, detail: "redirect to the provider" }]),
      );
      go(`/orders/${number}`);
      return null;
    }} />;
  } else if (order) {
    page = <OrderView order={order} pay={() => {
      set({ ...s, orders: s.orders.map((o) => (o.number === order.number ? { ...o, status: "paid" } : o)) });
      log({ kind: "webhook", name: `POST /api/payments/webhook/${order.payment}`, detail: "signature verified, idempotent: order marked paid", file: "server/modules/store/payments" });
    }} />;
  } else {
    page = <Catalog full={full} />;
  }
  return (
    <>
      <StoreBar a={s.a} cart={count} />
      {page}
    </>
  );
}

function enter(full: string, s: S): ServerEvent[] {
  const { path, query } = parsePath(full);
  const auth = accountEvents(full, s.a);
  if (auth.length) return auth;
  if (path.startsWith("/products/")) return [{ kind: "loader", name: "product_page", detail: `${path.slice(10)} with stock per warehouse`, file: "server/modules/store/catalog" }];
  if (path.startsWith("/catalog")) return [{ kind: "loader", name: path === "/catalog" ? "catalog_index" : "catalog_category", detail: `query ${JSON.stringify(Object.fromEntries(query))}`, file: "server/modules/store/catalog" }];
  if (path === "/cart") return [{ kind: "loader", name: "cart_page", detail: "cart from the cache by visitor cookie" }];
  if (path.startsWith("/orders/")) return [{ kind: "loader", name: "order_page", detail: path.slice(8) }];
  return [];
}

/** The `store` template: catalog, cart, checkout across warehouses, payments and the admin inventory. */
export default function StoreDemo() {
  const [s, set] = useState<S>(() => ({ a: seedAccounts(), cart: [], stock: seedStock(), orders: [] }));
  return <DemoFrame app="store" start="/catalog" dark onNavigate={(full) => enter(full, s)} render={(full) => <Routes full={full} s={s} set={set} />} />;
}
