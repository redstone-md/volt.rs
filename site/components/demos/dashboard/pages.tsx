import { useState } from "react";

import { DLink, parsePath, useDemo } from "@/components/demo/kit";
import { Button, Card, Input, money } from "@/components/demo/ui";
import { type Order, overview, PAGE_SIZE, type Status, STATUSES } from "./data";
import { Shell, StatusBadge } from "./shell";

export function Overview({ orders }: { orders: Order[] }) {
  const o = overview(orders);
  const max = Math.max(...o.days);
  return (
    <Shell>
      <h1 className="text-2xl font-semibold tracking-tight">Overview</h1>
      <div className="mt-5 grid grid-cols-2 gap-3 @4xl:grid-cols-4">
        {[["Revenue", money(o.revenue)], ["Orders", String(o.count)], ["Pending", String(o.pending)], ["Refund rate", `${(o.refundRate * 100).toFixed(1)}%`]].map(([k, v]) => (
          <Card key={k} className="p-4">
            <p className="text-sm text-zinc-500">{k}</p>
            <p className="mt-1 text-2xl font-semibold tabular-nums">{v}</p>
          </Card>
        ))}
      </div>
      <Card className="mt-4 p-5">
        <p className="font-semibold">Revenue this month</p>
        <p className="text-sm text-zinc-500">Refunded orders are left out. Hover a bar.</p>
        <div className="mt-5 flex h-40 items-end gap-[3px]">
          {o.days.map((v, i) => (
            <div key={i} className="group relative flex h-full flex-1 items-end">
              <div className="w-full rounded-sm bg-zinc-900 transition group-hover:bg-zinc-500" style={{ height: `${max ? (v / max) * 100 : 0}%` }} />
              <span className="pointer-events-none absolute bottom-full left-1/2 z-10 mb-1 hidden -translate-x-1/2 rounded bg-zinc-900 px-1.5 py-0.5 text-[11px] whitespace-nowrap text-white group-hover:block">
                Day {i + 1}: {money(v)}
              </span>
            </div>
          ))}
        </div>
      </Card>
      <Card className="mt-4 p-5">
        <p className="font-semibold">Recent orders</p>
        <ul className="mt-3 divide-y divide-zinc-100 text-sm">
          {o.recent.map((r) => (
            <li key={r.id} className="flex items-center gap-3 py-2">
              <DLink to={`/orders/${r.id}`} className="hover:underline">#{r.id} · {r.customer}</DLink>
              <span className="ml-auto"><StatusBadge status={r.status} /></span>
              <span className="w-20 text-right tabular-nums">{money(r.amountCents)}</span>
            </li>
          ))}
        </ul>
      </Card>
    </Shell>
  );
}

const href = (q: URLSearchParams, patch: Record<string, string | null>) => {
  const n = new URLSearchParams(q);
  for (const [k, v] of Object.entries(patch)) (v ? n.set(k, v) : n.delete(k));
  const s = n.toString();
  return `/orders${s ? `?${s}` : ""}`;
};

export function Orders({ full, orders }: { full: string; orders: Order[] }) {
  const { go } = useDemo();
  const { query } = parsePath(full);
  const status = query.get("status");
  const q = query.get("q") ?? "";
  const [search, setSearch] = useState(q);
  const page = Math.max(1, Number(query.get("page") ?? 1));
  const matching = orders.filter((o) => (!status || o.status === status) && (!q || `${o.customer} ${o.email} ${o.id}`.toLowerCase().includes(q.toLowerCase())));
  const pages = Math.max(1, Math.ceil(matching.length / PAGE_SIZE));
  const rows = matching.slice((page - 1) * PAGE_SIZE, page * PAGE_SIZE);
  return (
    <Shell>
      <h1 className="text-2xl font-semibold tracking-tight">Orders</h1>
      <p className="text-sm text-zinc-500">Filters, search and the page live in the URL, so the loader reads them with ctx.query().</p>
      <div className="mt-5 flex flex-wrap gap-2">
        {[null, ...STATUSES].map((s) => (
          <DLink key={s ?? "all"} to={href(query, { status: s, page: null })} className={`rounded-full border px-3 py-1 text-sm capitalize ${status === s ? "border-zinc-900 bg-zinc-900 text-white" : "border-zinc-200 hover:bg-zinc-50"}`}>
            {s ?? "All"}
          </DLink>
        ))}
        <form className="ml-auto flex w-full gap-2 @2xl:w-64" onSubmit={(e) => { e.preventDefault(); go(href(query, { q: search.trim() || null, page: null })); }}>
          <Input value={search} onChange={(e) => setSearch(e.target.value)} placeholder="Search customer or #id" aria-label="Search orders" />
          <Button type="submit" variant="outline">Go</Button>
        </form>
      </div>
      <Card className="mt-4 overflow-x-auto">
        <table className="w-full text-sm">
          <thead className="text-left text-zinc-500"><tr><th className="px-4 py-2.5 font-medium">Order</th><th className="px-4 py-2.5 font-medium">Customer</th><th className="px-4 py-2.5 font-medium">Status</th><th className="px-4 py-2.5 text-right font-medium">Amount</th></tr></thead>
          <tbody className="divide-y divide-zinc-100">
            {rows.map((o) => (
              <tr key={o.id} className="hover:bg-zinc-50">
                <td className="px-4 py-2.5"><DLink to={`/orders/${o.id}`} className="font-medium hover:underline">#{o.id}</DLink></td>
                <td className="px-4 py-2.5">{o.customer}<span className="hidden text-zinc-500 @2xl:inline"> · {o.email}</span></td>
                <td className="px-4 py-2.5"><StatusBadge status={o.status} /></td>
                <td className="px-4 py-2.5 text-right tabular-nums">{money(o.amountCents)}</td>
              </tr>
            ))}
            {rows.length === 0 && <tr><td colSpan={4} className="px-4 py-8 text-center text-zinc-500">No orders match. Clear the search or pick another status.</td></tr>}
          </tbody>
        </table>
      </Card>
      <div className="mt-4 flex items-center justify-between text-sm text-zinc-500">
        <span>{matching.length} orders · page {page} of {pages}</span>
        <span className="flex gap-2">
          <Button variant="outline" disabled={page <= 1} onClick={() => go(href(query, { page: String(page - 1) }))}>Previous</Button>
          <Button variant="outline" disabled={page >= pages} onClick={() => go(href(query, { page: String(page + 1) }))}>Next</Button>
        </span>
      </div>
    </Shell>
  );
}

export function OrderPage({ order, setStatus }: { order: Order; setStatus: (s: Status) => void }) {
  return (
    <Shell>
      <DLink to="/orders" className="text-sm text-zinc-500 hover:text-zinc-900">← Orders</DLink>
      <div className="mt-2 flex items-center gap-3">
        <h1 className="text-2xl font-semibold tracking-tight">Order #{order.id}</h1>
        <StatusBadge status={order.status} />
      </div>
      <Card className="mt-5 grid gap-4 p-5 text-sm @2xl:grid-cols-3">
        <div><p className="text-zinc-500">Customer</p><p className="font-medium">{order.customer}</p><p className="text-zinc-500">{order.email}</p></div>
        <div><p className="text-zinc-500">Amount</p><p className="font-medium tabular-nums">{money(order.amountCents)}</p></div>
        <div><p className="text-zinc-500">Placed</p><p className="font-medium">Day {order.day} of the month</p></div>
      </Card>
      <Card className="mt-4 p-5">
        <p className="font-semibold">Change status</p>
        <p className="text-sm text-zinc-500">Runs the change_status action, which revalidates this page, the list and the overview.</p>
        <div className="mt-4 flex flex-wrap gap-2">
          {STATUSES.map((s) => (
            <Button key={s} variant={s === order.status ? "primary" : "outline"} className="capitalize" disabled={s === order.status} onClick={() => setStatus(s)}>{s}</Button>
          ))}
        </div>
      </Card>
    </Shell>
  );
}
