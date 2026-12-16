import type { Order } from "@volt/api";

import { formatMoney } from "@/lib/money";

/** Lines and totals of an order, for the customer's order page and the admin. */
export function OrderSummary({ order }: { order: Order }) {
  const money = (minor: { minor: number }) => formatMoney(minor, order.currency);
  return (
    <div className="space-y-4">
      <ul className="divide-y rounded-2xl border">
        {order.lines.map((line) => (
          <li key={line.variantId} className="flex items-center gap-4 p-4">
            <div className="size-16 shrink-0 overflow-hidden rounded-lg bg-muted">
              {line.image && <img src={line.image} alt="" className="size-full object-cover" />}
            </div>
            <div className="flex-1">
              <p className="font-medium">{line.title}</p>
              <p className="text-sm text-muted-foreground">{[line.variantTitle, line.sku].filter(Boolean).join(" · ")}</p>
            </div>
            <p className="text-sm tabular-nums text-muted-foreground">
              {line.quantity} × {money(line.unitPrice)}
            </p>
            <p className="w-24 text-right font-medium tabular-nums">{money(line.total)}</p>
          </li>
        ))}
      </ul>
      <dl className="ml-auto max-w-xs space-y-1 text-sm">
        <div className="flex justify-between"><dt className="text-muted-foreground">Subtotal</dt><dd className="tabular-nums">{money(order.subtotal)}</dd></div>
        <div className="flex justify-between"><dt className="text-muted-foreground">Delivery</dt><dd className="tabular-nums">{money(order.shipping)}</dd></div>
        <div className="flex justify-between border-t pt-2 text-base font-semibold"><dt>Total</dt><dd className="tabular-nums">{money(order.total)}</dd></div>
      </dl>
    </div>
  );
}
