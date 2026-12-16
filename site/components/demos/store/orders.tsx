import { useState } from "react";

import { useDemo } from "@/components/demo/kit";
import { Badge, Button, Card, Input, Label, money } from "@/components/demo/ui";
import { type Line, type Order, PRODUCTS, type Stock, WAREHOUSES } from "./data";

const choice = "flex cursor-pointer items-center gap-3 rounded-lg border p-3 text-sm";

export function Checkout({ cart, place }: { cart: Line[]; place: (o: Pick<Order, "email" | "shipping" | "payment">) => string | null }) {
  const [email, setEmail] = useState("grace@example.com");
  const [shipping, setShipping] = useState<Order["shipping"]>("pickup");
  const [payment, setPayment] = useState<Order["payment"]>("cod");
  const [error, setError] = useState("");
  const sum = cart.reduce((s, l) => s + PRODUCTS.find((p) => p.slug === l.slug)!.cents * l.qty, 0);
  const radio = <T extends string>(value: T, current: T, set: (v: T) => void, label: string, hint: string) => (
    <label className={`${choice} ${value === current ? "border-violet-400 bg-violet-500/10" : "border-white/15"}`}>
      <input type="radio" className="accent-violet-400" checked={value === current} onChange={() => set(value)} />
      <span><span className="block font-medium">{label}</span><span className="block text-zinc-500">{hint}</span></span>
    </label>
  );
  return (
    <div className="p-5 @3xl:p-8">
      <h1 className="text-3xl font-semibold tracking-tight">Checkout</h1>
      <form className="mt-6 grid gap-6 @4xl:grid-cols-[1fr_280px]" onSubmit={(e) => { e.preventDefault(); setError(place({ email, shipping, payment }) ?? ""); }}>
        <div className="space-y-5">
          <div><Label htmlFor="st-email">Email</Label><Input tone="dark" id="st-email" value={email} onChange={(e) => setEmail(e.target.value)} /></div>
          <fieldset className="grid gap-2 @2xl:grid-cols-2"><legend className="mb-2 text-sm font-medium">Delivery</legend>
            {radio("pickup", shipping, setShipping, "Pickup", "Free, from the nearest point")}
            {radio("courier", shipping, setShipping, "Courier", "$5.00, 1 to 2 days")}
          </fieldset>
          <fieldset className="grid gap-2 @2xl:grid-cols-3"><legend className="mb-2 text-sm font-medium">Payment</legend>
            {radio("cod", payment, setPayment, "Cash on delivery", "Pay when it arrives")}
            {radio("stripe", payment, setPayment, "Card", "Stripe Checkout")}
            {radio("yookassa", payment, setPayment, "YooKassa", "Cards and SBP")}
          </fieldset>
        </div>
        <Card tone="dark" className="h-fit p-5 text-sm">
          <div className="flex justify-between"><span className="text-zinc-400">Items</span><span className="tabular-nums">{money(sum)}</span></div>
          <div className="mt-1 flex justify-between"><span className="text-zinc-400">Delivery</span><span className="tabular-nums">{money(shipping === "courier" ? 500 : 0)}</span></div>
          <div className="mt-3 flex justify-between border-t border-white/10 pt-3 font-semibold"><span>Total</span><span className="tabular-nums">{money(sum + (shipping === "courier" ? 500 : 0))}</span></div>
          <Button tone="dark" type="submit" className="mt-4 w-full" disabled={!cart.length}>Place order</Button>
          {error && <p className="mt-3 text-red-400">{error}</p>}
        </Card>
      </form>
    </div>
  );
}

export function OrderView({ order, pay }: { order: Order; pay: () => void }) {
  const sum = order.lines.reduce((s, l) => s + l.cents * l.qty, 0) + (order.shipping === "courier" ? 500 : 0);
  const name = (id: string) => WAREHOUSES.find((w) => w.id === id)!.name;
  return (
    <div className="p-5 @3xl:p-8">
      <div className="flex flex-wrap items-center gap-3">
        <h1 className="text-3xl font-semibold tracking-tight">Order {order.number}</h1>
        <Badge color={order.status === "awaiting payment" ? "amber" : "green"}>{order.status}</Badge>
      </div>
      <Card tone="dark" className="mt-6 divide-y divide-white/10">
        {order.lines.map((l) => {
          const p = PRODUCTS.find((x) => x.slug === l.slug)!;
          return (
            <div key={l.slug + l.variant} className="flex flex-wrap items-center gap-3 p-4 text-sm">
              <span className="flex-1 font-medium">{p.title} <span className="font-normal text-zinc-500">{l.variant}</span></span>
              <span className="text-zinc-400">{l.qty} × {money(l.cents)}</span>
              <span className="w-full font-mono text-xs text-zinc-500 @2xl:w-auto">{l.from.map((f) => `× ${f.qty} from ${name(f.from)}`).join(", ")}</span>
            </div>
          );
        })}
        <div className="flex justify-between p-4 font-semibold"><span>Total</span><span className="tabular-nums">{money(sum)}</span></div>
      </Card>
      {order.status === "awaiting payment" && (
        <Card tone="dark" className="mt-4 flex flex-wrap items-center gap-3 p-4 text-sm">
          <span className="flex-1 text-zinc-300">Unpaid online orders are cancelled after a timeout and their stock goes back.</span>
          <Button tone="dark" onClick={pay}>Pay with {order.payment === "stripe" ? "Stripe" : "YooKassa"}</Button>
        </Card>
      )}
    </div>
  );
}

export function Inventory({ stock, orders }: { stock: Stock; orders: Order[] }) {
  return (
    <>
      <h1 className="text-2xl font-semibold tracking-tight">Inventory</h1>
      <p className="mt-1 text-sm text-zinc-400">Stock per warehouse. Placing an order reserves units here, highest priority warehouse first.</p>
      <Card tone="dark" className="mt-5 overflow-x-auto">
        <table className="w-full text-sm">
          <thead className="text-left text-zinc-400"><tr><th className="px-4 py-2.5 font-medium">Product</th>{WAREHOUSES.map((w) => <th key={w.id} className="px-4 py-2.5 text-right font-medium">{w.name}</th>)}</tr></thead>
          <tbody className="divide-y divide-white/10">
            {PRODUCTS.map((p) => (
              <tr key={p.slug}><td className="px-4 py-2.5">{p.title} <span className="font-mono text-xs text-zinc-500">{p.sku}</span></td>{WAREHOUSES.map((w) => <td key={w.id} className={`px-4 py-2.5 text-right tabular-nums ${stock[p.slug][w.id] ? "" : "text-red-400"}`}>{stock[p.slug][w.id]}</td>)}</tr>
            ))}
          </tbody>
        </table>
      </Card>
      <p className="mt-6 font-semibold">Orders</p>
      {orders.length === 0 ? <p className="mt-2 text-sm text-zinc-400">None yet. Buy all three Arc Mugs to see one order split across both warehouses.</p> : (
        <ul className="mt-2 space-y-1 text-sm">{orders.map((o) => <li key={o.number} className="flex gap-3"><span className="font-mono">{o.number}</span><span className="text-zinc-400">{o.email}</span><Badge color={o.status === "awaiting payment" ? "amber" : "green"}>{o.status}</Badge></li>)}</ul>
      )}
    </>
  );
}
