import type { OrderStatus } from "@volt/api";
import { setOrderStatus } from "@volt/api";
import { useAction } from "volt-rs/actions";

import { statusLabel } from "@/components/store/order-status";
import { Button } from "@/components/ui/button";

import { FormError } from "./form-error";

const hints: Partial<Record<OrderStatus, string>> = {
  shipped: "Takes the reserved units out of the warehouses",
  cancelled: "Returns the reserved units to stock",
  refunded: "Refunds the payment through its provider",
};

/** Buttons for the statuses this order may move to next. */
export function OrderActions({ id, next }: { id: string; next: OrderStatus[] }) {
  const change = useAction(setOrderStatus, { refresh: true });
  if (next.length === 0) return <p className="text-sm text-muted-foreground">This order is closed.</p>;
  return (
    <div className="space-y-3">
      {next.map((status) => (
        <div key={status} className="flex items-center gap-3">
          <Button
            variant={status === "cancelled" || status === "refunded" ? "outline" : "default"}
            size="sm"
            className="w-40"
            disabled={change.pending}
            onClick={() => change.run({ id, status }).catch(() => null)}
          >
            Mark {statusLabel(status).toLowerCase()}
          </Button>
          {hints[status] && <span className="text-xs text-muted-foreground">{hints[status]}</span>}
        </div>
      ))}
      <FormError error={change.error} />
    </div>
  );
}
