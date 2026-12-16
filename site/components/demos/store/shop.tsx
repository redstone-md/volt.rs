import { useState } from "react";

import { DLink, parsePath, useDemo } from "@/components/demo/kit";
import { Button, Card, money } from "@/components/demo/ui";
import { CATEGORIES, inCategory, type Line, type Product, PRODUCTS, type Stock, total, WAREHOUSES } from "./data";
import { Picture, Price } from "./ui";

export function Catalog({ full }: { full: string }) {
  const { path, query } = parsePath(full);
  const slug = path.startsWith("/catalog/") ? path.slice(9) : null;
  const brand = query.get("brand");
  const sort = query.get("sort") ?? "newest";
  const scope = PRODUCTS.filter((p) => !slug || inCategory(p, slug));
  const brands = [...new Set(scope.map((p) => p.brand))].sort();
  const list = scope.filter((p) => !brand || p.brand === brand).sort((a, b) => (sort === "price" ? a.cents - b.cents : 0));
  const cat = CATEGORIES.find((c) => c.slug === slug);
  const qs = (patch: Record<string, string | null>) => {
    const n = new URLSearchParams(query);
    for (const [k, v] of Object.entries(patch)) (v ? n.set(k, v) : n.delete(k));
    return `${path}${n.toString() ? `?${n}` : ""}`;
  };
  return (
    <div className="p-5 @3xl:p-8">
      <p className="text-sm text-zinc-500"><DLink to="/catalog" className="hover:text-white">Catalog</DLink>{cat && <> / {cat.name}</>}</p>
      <div className="mt-1 flex items-baseline justify-between"><h1 className="text-3xl font-semibold tracking-tight">{cat?.name ?? "All products"}</h1><span className="text-sm text-zinc-500">{list.length} products</span></div>
      <div className="mt-6 grid gap-6 @3xl:grid-cols-[180px_1fr]">
        <aside className="space-y-5 text-sm">
          <nav className="flex flex-wrap gap-1 @3xl:flex-col">
            <DLink to="/catalog" className={`rounded-md px-2 py-1 ${!slug ? "bg-white/10" : "text-zinc-400 hover:text-white"}`}>All products</DLink>
            {CATEGORIES.map((c) => (
              <DLink key={c.slug} to={`/catalog/${c.slug}`} className={`rounded-md px-2 py-1 ${c.parent ? "@3xl:pl-5" : ""} ${slug === c.slug ? "bg-white/10" : "text-zinc-400 hover:text-white"}`}>{c.name}</DLink>
            ))}
          </nav>
          <div>
            <p className="mb-2 text-zinc-400">Sort by</p>
            <div className="flex gap-1">{[["newest", "Newest"], ["price", "Price"]].map(([v, l]) => <DLink key={v} to={qs({ sort: v === "newest" ? null : v })} className={`rounded-md border px-2 py-1 ${sort === v ? "border-violet-400 text-white" : "border-white/15 text-zinc-400"}`}>{l}</DLink>)}</div>
          </div>
          <div>
            <p className="mb-2 text-zinc-400">Brand</p>
            {brands.map((b) => (
              <DLink key={b} to={qs({ brand: brand === b ? null : b })} className="flex items-center gap-2 py-0.5 text-zinc-300">
                <span className={`size-3.5 rounded-sm border ${brand === b ? "border-violet-400 bg-violet-400" : "border-white/30"}`} />{b}
              </DLink>
            ))}
          </div>
        </aside>
        <div className="grid grid-cols-2 gap-3 @4xl:grid-cols-3">
          {list.map((p) => (
            <DLink key={p.slug} to={`/products/${p.slug}`} className="group rounded-xl border border-white/10 bg-white/[.03] p-3 hover:border-white/25">
              <Picture p={p} className="aspect-square" />
              <p className="mt-3 text-xs text-zinc-500 uppercase">{p.brand}</p>
              <p className="font-medium group-hover:underline">{p.title}</p>
              <p className="text-sm"><Price p={p} /></p>
            </DLink>
          ))}
        </div>
      </div>
    </div>
  );
}

export function ProductPage({ p, stock, onAdd }: { p: Product; stock: Stock; onAdd: (l: Line) => void }) {
  const [variant, setVariant] = useState(p.variants[0]);
  const [added, setAdded] = useState(false);
  const left = total(stock, p.slug);
  const where = WAREHOUSES.filter((w) => (stock[p.slug][w.id] ?? 0) > 0).map((w) => w.name).join(", ");
  return (
    <div className="grid gap-8 p-5 @3xl:grid-cols-2 @3xl:p-8">
      <Picture p={p} className="aspect-square" />
      <div>
        <p className="text-sm text-zinc-500 uppercase">{p.brand}</p>
        <h1 className="mt-1 text-3xl font-semibold tracking-tight">{p.title}</h1>
        <p className="mt-3 text-xl text-violet-300"><Price p={p} /></p>
        {p.variants.length > 1 && (
          <div className="mt-5 flex flex-wrap gap-2">
            {p.variants.map((v) => <button key={v} type="button" onClick={() => setVariant(v)} className={`min-w-10 rounded-full border px-3 py-1.5 text-sm ${v === variant ? "border-white bg-white text-black" : "border-white/15"}`}>{v}</button>)}
          </div>
        )}
        <p className={`mt-4 text-sm ${left ? "text-emerald-400" : "text-red-400"}`}>{left ? `${left} in stock` : "Out of stock"}{where && <span className="text-zinc-500"> · {where}</span>}</p>
        <Button tone="dark" className="mt-4" disabled={!left} onClick={() => { onAdd({ slug: p.slug, variant, qty: 1 }); setAdded(true); }}>{added ? "Added, add another" : "Add to cart"}</Button>
        <p className="mt-3 font-mono text-xs text-zinc-500">SKU {p.sku}-{variant.replace(/\s+/g, "").toUpperCase()}</p>
        <p className="mt-6 text-sm leading-6 text-zinc-400">Made in small batches. Demo product seeded by the store template: edit it in the admin panel or replace the catalog through the exchange API.</p>
      </div>
    </div>
  );
}

export function Cart({ cart, setCart }: { cart: Line[]; setCart: (c: Line[]) => void }) {
  const { go, log } = useDemo();
  const lines = cart.map((l) => ({ ...l, p: PRODUCTS.find((p) => p.slug === l.slug)! }));
  const sum = lines.reduce((s, l) => s + l.p.cents * l.qty, 0);
  const change = (i: number, qty: number) => {
    setCart(qty ? cart.map((l, n) => (n === i ? { ...l, qty } : l)) : cart.filter((_, n) => n !== i));
    log({ kind: "action", name: "update_cart_line", detail: `${cart[i].slug} × ${qty}`, file: "server/modules/store/cart" });
  };
  return (
    <div className="p-5 @3xl:p-8">
      <h1 className="text-3xl font-semibold tracking-tight">Cart</h1>
      {lines.length === 0 ? (
        <p className="mt-4 text-zinc-400">Your cart is empty. <DLink to="/catalog" className="text-white underline">Browse the catalog</DLink></p>
      ) : (
        <div className="mt-6 grid gap-6 @4xl:grid-cols-[1fr_280px]">
          <Card tone="dark" className="divide-y divide-white/10">
            {lines.map((l, i) => (
              <div key={`${l.slug}-${l.variant}`} className="flex items-center gap-3 p-3">
                <Picture p={l.p} className="size-14 shrink-0" />
                <div className="min-w-0 flex-1"><p className="font-medium">{l.p.title}</p><p className="text-sm text-zinc-500">{l.variant}</p></div>
                <div className="flex items-center gap-1">
                  <Button tone="dark" variant="outline" className="h-8 w-8 px-0" onClick={() => change(i, l.qty - 1)} aria-label="One less">−</Button>
                  <span className="w-6 text-center tabular-nums">{l.qty}</span>
                  <Button tone="dark" variant="outline" className="h-8 w-8 px-0" onClick={() => change(i, l.qty + 1)} aria-label="One more">+</Button>
                </div>
                <span className="w-20 text-right tabular-nums">{money(l.p.cents * l.qty)}</span>
              </div>
            ))}
          </Card>
          <Card tone="dark" className="h-fit p-5">
            <div className="flex justify-between"><span className="text-zinc-400">Subtotal</span><span className="tabular-nums">{money(sum)}</span></div>
            <Button tone="dark" className="mt-4 w-full" onClick={() => go("/checkout")}>Checkout</Button>
            <p className="mt-3 text-xs text-zinc-500">The cart lives in the cache and follows you into your account when you sign in.</p>
          </Card>
        </div>
      )}
    </div>
  );
}
