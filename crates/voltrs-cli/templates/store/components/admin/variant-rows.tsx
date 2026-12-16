import { Plus, Trash2 } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { toMajor, toMinor } from "@/lib/money";

/** A variant as the form edits it: prices stay strings until saved. */
export interface VariantDraft {
  id?: string | null;
  sku: string;
  title: string;
  price: string;
  compareAtPrice: string;
}

export const toDraft = (v: { id: string; sku: string; title: string; price: { minor: number }; compareAtPrice?: { minor: number } | null }): VariantDraft => ({
  id: v.id,
  sku: v.sku,
  title: v.title,
  price: toMajor(v.price.minor),
  compareAtPrice: v.compareAtPrice ? toMajor(v.compareAtPrice.minor) : "",
});

export const fromDraft = (v: VariantDraft) => ({
  id: v.id ?? null,
  sku: v.sku.trim(),
  title: v.title.trim(),
  price: toMinor(v.price || "0"),
  compareAtPrice: v.compareAtPrice ? toMinor(v.compareAtPrice) : null,
});

/** Editable rows of variants: SKU, option title, price and the old price for sales. */
export function VariantRows({ variants, onChange }: { variants: VariantDraft[]; onChange: (variants: VariantDraft[]) => void }) {
  const update = (index: number, patch: Partial<VariantDraft>) => onChange(variants.map((v, i) => (i === index ? { ...v, ...patch } : v)));
  return (
    <div className="space-y-2">
      <div className="grid grid-cols-[1fr_1fr_7rem_7rem_2.25rem] gap-2 text-xs text-muted-foreground">
        <span>SKU</span>
        <span>Option</span>
        <span>Price</span>
        <span>Old price</span>
      </div>
      {variants.map((variant, index) => (
        <div key={variant.id ?? `new-${index}`} className="grid grid-cols-[1fr_1fr_7rem_7rem_2.25rem] gap-2">
          <Input value={variant.sku} onChange={(e) => update(index, { sku: e.target.value })} placeholder="TS-ARC-M" required />
          <Input value={variant.title} onChange={(e) => update(index, { title: e.target.value })} placeholder="M" />
          <Input value={variant.price} onChange={(e) => update(index, { price: e.target.value })} inputMode="decimal" required />
          <Input value={variant.compareAtPrice} onChange={(e) => update(index, { compareAtPrice: e.target.value })} inputMode="decimal" />
          <Button type="button" variant="ghost" size="icon" onClick={() => onChange(variants.filter((_, i) => i !== index))} aria-label="Remove variant" disabled={variants.length === 1}>
            <Trash2 />
          </Button>
        </div>
      ))}
      <Button type="button" variant="outline" size="sm" onClick={() => onChange([...variants, { sku: "", title: "", price: variants.at(-1)?.price ?? "0", compareAtPrice: "" }])}>
        <Plus /> Add variant
      </Button>
    </div>
  );
}
