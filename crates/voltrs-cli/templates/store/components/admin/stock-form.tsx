import type { Warehouse } from "@volt/api";
import { adjustStock, transferStock } from "@volt/api";
import { useState } from "react";
import { useAction } from "volt-rs/actions";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { NativeSelect } from "@/components/ui/native-select";

import { FormError } from "./form-error";

type Mode = "receipt" | "adjustment" | "transfer";

/** Receive, recount or move stock of one variant. Every change lands in the movement ledger. */
export function StockForm({ variantId, productId, warehouseId, warehouses }: {
  variantId: string;
  productId: string;
  warehouseId: string;
  warehouses: Warehouse[];
}) {
  const [mode, setMode] = useState<Mode>("receipt");
  const adjust = useAction(adjustStock, { refresh: true });
  const transfer = useAction(transferStock, { refresh: true });
  const pending = adjust.pending || transfer.pending;
  const submit = async (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const form = new FormData(event.currentTarget);
    const quantity = Number(form.get("quantity"));
    const note = String(form.get("note") ?? "");
    if (mode === "transfer") {
      await transfer.run({ variantId, productId, from: warehouseId, to: String(form.get("to")), quantity, note }).catch(() => null);
    } else {
      await adjust.run({ variantId, productId, warehouseId, kind: mode, quantity, note }).catch(() => null);
    }
    event.currentTarget?.reset();
  };
  const others = warehouses.filter((w) => w.id !== warehouseId);
  return (
    <form onSubmit={submit} className="flex flex-wrap items-center gap-2">
      <NativeSelect value={mode} onChange={(e) => setMode(e.target.value as Mode)} className="w-32" aria-label="Action">
        <option value="receipt">Receive</option>
        <option value="adjustment">Set count</option>
        {others.length > 0 && <option value="transfer">Move to</option>}
      </NativeSelect>
      {mode === "transfer" && (
        <NativeSelect name="to" className="w-36" aria-label="Destination">
          {others.map((w) => (
            <option key={w.id} value={w.id}>
              {w.name}
            </option>
          ))}
        </NativeSelect>
      )}
      <Input name="quantity" type="number" min={mode === "adjustment" ? 0 : 1} required className="w-20" aria-label="Quantity" />
      <Input name="note" placeholder="Note" className="w-32" aria-label="Note" />
      <Button type="submit" size="sm" disabled={pending}>
        Apply
      </Button>
      <FormError error={adjust.error ?? transfer.error} />
    </form>
  );
}
