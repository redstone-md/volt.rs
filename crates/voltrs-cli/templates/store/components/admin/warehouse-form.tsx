import type { Warehouse } from "@volt/api";
import { saveWarehouse } from "@volt/api";
import { useAction } from "volt-rs/actions";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

import { FormError } from "./form-error";

/** Creates a warehouse, or edits one when `warehouse` is given. */
export function WarehouseForm({ warehouse, onSaved }: { warehouse?: Warehouse; onSaved?: () => void }) {
  const save = useAction(saveWarehouse, { refresh: true });
  const submit = async (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const element = event.currentTarget;
    const form = new FormData(element);
    const saved = await save
      .run({
        id: warehouse?.id ?? null,
        code: String(form.get("code")),
        name: String(form.get("name")),
        address: String(form.get("address") ?? ""),
        priority: Number(form.get("priority") || 10),
        active: form.get("active") === "on",
      })
      .catch(() => null);
    if (saved) {
      if (!warehouse) element.reset();
      onSaved?.();
    }
  };
  return (
    <form onSubmit={submit} className="grid gap-3 sm:grid-cols-2">
      <Label>
        Code
        <Input name="code" defaultValue={warehouse?.code} placeholder="MAIN" required />
      </Label>
      <Label>
        Name
        <Input name="name" defaultValue={warehouse?.name} required />
      </Label>
      <Label className="sm:col-span-2">
        Address
        <Input name="address" defaultValue={warehouse?.address} />
      </Label>
      <Label>
        Priority (lower ships first)
        <Input name="priority" type="number" defaultValue={warehouse?.priority ?? 10} />
      </Label>
      <label className="flex items-center gap-2 self-end pb-2 text-sm">
        <input type="checkbox" name="active" defaultChecked={warehouse?.active ?? true} className="size-4 accent-primary" />
        Ships orders
      </label>
      <div className="space-y-2 sm:col-span-2">
        <FormError error={save.error} />
        <Button type="submit" disabled={save.pending}>
          {warehouse ? "Save warehouse" : "Add warehouse"}
        </Button>
      </div>
    </form>
  );
}
