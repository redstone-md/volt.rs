"use client";

import { useState } from "react";

import { DemoFrame, parsePath, type ServerEvent, useDemo } from "@/components/demo/kit";
import { type Order, SEED, type Status } from "./data";
import { OrderPage, Orders, Overview } from "./pages";
import { Shell } from "./shell";

function enter(full: string): ServerEvent[] {
  const { path, query } = parsePath(full);
  if (path === "/") return [{ kind: "loader", name: 'overview  #[loader("/")]', detail: "KPIs and 30 daily totals", file: "server/orders/mod.rs" }];
  if (path === "/orders") return [{ kind: "loader", name: 'orders  #[loader("/orders")]', detail: `ctx.query() = ${JSON.stringify(Object.fromEntries(query))}`, file: "server/orders/mod.rs" }];
  if (path.startsWith("/orders/")) return [{ kind: "loader", name: 'order  #[loader("/orders/[id]")]', detail: `id = ${path.slice(8)}`, file: "server/orders/mod.rs" }];
  return [{ kind: "cache", name: path, detail: "prerendered page from memory" }];
}

function Router({ full, orders, setOrders }: { full: string; orders: Order[]; setOrders: (o: Order[]) => void }) {
  const { log } = useDemo();
  const { path } = parsePath(full);
  if (path === "/orders") return <Orders key={full} full={full} orders={orders} />;
  const m = path.match(/^\/orders\/(\d+)$/);
  const order = m && orders.find((o) => o.id === Number(m[1]));
  if (order) {
    const setStatus = (status: Status) => {
      setOrders(orders.map((o) => (o.id === order.id ? { ...o, status } : o)));
      log(
        { kind: "action", name: "change_status", detail: `{ id: ${order.id}, status: "${status}" }`, file: "server/orders/mod.rs" },
        { kind: "cache", name: "revalidate_path", detail: `/orders/${order.id}, /orders, /` },
      );
    };
    return <OrderPage order={order} setStatus={setStatus} />;
  }
  if (path === "/about") {
    return (
      <Shell>
        <h1 className="text-2xl font-semibold tracking-tight">About</h1>
        <p className="mt-2 max-w-prose text-zinc-500">Orders are sample data kept in memory by OrderStore. The Status enum in Rust becomes the &quot;pending&quot; | &quot;paid&quot; | &quot;shipped&quot; | &quot;refunded&quot; union in @volt/api.</p>
      </Shell>
    );
  }
  return <Overview orders={orders} />;
}

/** The `dashboard` template: KPIs, an orders table filtered through the URL, and status changes. */
export default function DashboardDemo() {
  const [orders, setOrders] = useState(SEED);
  return <DemoFrame app="dashboard" start="/" onNavigate={enter} render={(full) => <Router full={full} orders={orders} setOrders={setOrders} />} />;
}
