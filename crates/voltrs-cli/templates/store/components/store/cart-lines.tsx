import type { CartLine } from "@volt/api";
import { updateCartLine } from "@volt/api";
import { Minus, Plus, X } from "lucide-react";
import { useAction } from "volt-rs/actions";
import Link from "volt-rs/link";

import { Button } from "@/components/ui/button";
import { formatMoney } from "@/lib/money";

import { notifyCartChanged } from "./cart-button";

/** Editable cart lines; each change runs the Rust action and reloads the page data. */
export function CartLines({ lines, currency }: { lines: CartLine[]; currency: string }) {
  const { run, pending } = useAction(updateCartLine, { refresh: true });
  const set = async (variantId: string, quantity: number) => {
    await run({ variantId, quantity });
    notifyCartChanged();
  };
  return (
    <ul className="divide-y rounded-2xl border">
      {lines.map((line) => (
        <li key={line.variantId} className="flex gap-4 p-4">
          <Link href={`/products/${line.productSlug}`} className="size-24 shrink-0 overflow-hidden rounded-xl bg-muted">
            {line.image && <img src={line.image} alt={line.title} className="size-full object-cover" />}
          </Link>
          <div className="flex flex-1 flex-col justify-between gap-2">
            <div className="flex items-start justify-between gap-4">
              <div>
                <Link href={`/products/${line.productSlug}`} className="font-medium hover:underline">
                  {line.title}
                </Link>
                <p className="text-sm text-muted-foreground">{[line.variantTitle, line.sku].filter(Boolean).join(" · ")}</p>
                {line.quantity > line.available && (
                  <p className="text-sm text-destructive">{line.available === 0 ? "Sold out" : `Only ${line.available} left`}</p>
                )}
              </div>
              <p className="font-medium tabular-nums">{formatMoney(line.total, currency)}</p>
            </div>
            <div className="flex items-center gap-2">
              <Button variant="outline" size="icon" className="size-8" disabled={pending} onClick={() => set(line.variantId, line.quantity - 1)} aria-label="One less">
                <Minus />
              </Button>
              <span className="w-8 text-center tabular-nums">{line.quantity}</span>
              <Button variant="outline" size="icon" className="size-8" disabled={pending} onClick={() => set(line.variantId, line.quantity + 1)} aria-label="One more">
                <Plus />
              </Button>
              <Button variant="ghost" size="sm" className="ml-auto text-muted-foreground" disabled={pending} onClick={() => set(line.variantId, 0)}>
                <X /> Remove
              </Button>
            </div>
          </div>
        </li>
      ))}
    </ul>
  );
}
