import { DLink } from "@/components/demo/kit";
import { money } from "@/components/demo/ui";
import { SiteBar } from "../fullstack/shell";
import type { Accounts } from "../fullstack/state";
import type { Product } from "./data";

export function Picture({ p, className = "" }: { p: Product; className?: string }) {
  return (
    <div className={`relative overflow-hidden rounded-lg ${className}`} style={{ background: `linear-gradient(160deg, ${p.hue[0]}55, #f4f4f5)` }} aria-hidden>
      <div className="absolute top-[14%] left-[18%] aspect-square w-[52%] rounded-full" style={{ background: `radial-gradient(circle at 35% 30%, ${p.hue[0]}, ${p.hue[1]})` }} />
      <div className="absolute top-[45%] left-[48%] aspect-square w-[34%] rounded-full border border-white/70" />
    </div>
  );
}

export function StoreBar({ a, cart }: { a: Accounts; cart: number }) {
  return (
    <SiteBar
      brand="store-app"
      a={a}
      links={[["/catalog", "Catalog"], ["/admin/inventory", "Admin"]]}
      right={<DLink to="/cart" className="rounded-md border border-white/15 px-2.5 py-1 text-zinc-300 hover:text-white">Cart · {cart}</DLink>}
    />
  );
}

export function Price({ p }: { p: Product }) {
  return (
    <span className="tabular-nums">
      {money(p.cents)} {p.was && <span className="text-zinc-500 line-through">{money(p.was)}</span>}
    </span>
  );
}
