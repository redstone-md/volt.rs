import type { Variant, VariantStock } from "@volt/api";
import { addToCart } from "@volt/api";
import { Check, ShoppingBag } from "lucide-react";
import { useState } from "react";
import { useAction } from "volt-rs/actions";
import Link from "volt-rs/link";

import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

import { notifyCartChanged } from "./cart-button";
import { Price } from "./price";

/** Variant picker, availability and the add-to-cart button of the product page. */
export function AddToCart({ variants, stock, currency }: { variants: Variant[]; stock: VariantStock[]; currency: string }) {
  const firstInStock = variants.find((v) => available(stock, v.id) > 0) ?? variants[0];
  const [selected, setSelected] = useState(firstInStock?.id);
  const { run, pending, data, error } = useAction(addToCart);
  const variant = variants.find((v) => v.id === selected) ?? variants[0];
  if (!variant) return null;
  const left = available(stock, variant.id);
  const where = stock.find((s) => s.variantId === variant.id)?.warehouses ?? [];
  const add = async () => {
    await run({ variantId: variant.id, quantity: 1 });
    notifyCartChanged();
  };
  return (
    <div className="space-y-6">
      <Price price={variant.price} compareAt={variant.compareAtPrice} currency={currency} className="text-2xl" />
      {variants.length > 1 && (
        <div className="flex flex-wrap gap-2" role="radiogroup" aria-label="Variant">
          {variants.map((v) => (
            <button
              key={v.id}
              type="button"
              role="radio"
              aria-checked={v.id === variant.id}
              onClick={() => setSelected(v.id)}
              className={cn(
                "min-w-12 rounded-full border px-4 py-2 text-sm transition-colors hover:border-foreground",
                v.id === variant.id && "border-foreground bg-foreground text-background",
                available(stock, v.id) === 0 && "text-muted-foreground line-through decoration-1",
              )}
            >
              {v.title || v.sku}
            </button>
          ))}
        </div>
      )}
      <p className={cn("text-sm", left > 0 ? "text-emerald-600 dark:text-emerald-400" : "text-muted-foreground")}>
        {left > 0 ? `${left} in stock` : "Out of stock"}
        {where.length > 0 && <span className="text-muted-foreground"> · {where.map((w) => w.name).join(", ")}</span>}
      </p>
      <div className="flex flex-wrap gap-3">
        <Button size="lg" onClick={add} disabled={pending || left === 0} className="min-w-48">
          {data ? <Check /> : <ShoppingBag />}
          {data ? "Added" : "Add to cart"}
        </Button>
        {data && (
          <Button asChild size="lg" variant="outline">
            <Link href="/cart">View cart ({data.count})</Link>
          </Button>
        )}
      </div>
      {error instanceof Error && <p className="text-sm text-destructive">{error.message}</p>}
      <p className="text-xs text-muted-foreground">SKU {variant.sku}</p>
    </div>
  );
}

function available(stock: VariantStock[], id: string) {
  return stock.find((s) => s.variantId === id)?.available ?? 0;
}
