import type { OrderStatus } from "@volt/api";

import { Badge } from "@/components/ui/badge";
import { cn } from "@/lib/utils";

const labels: Record<OrderStatus, string> = {
  pending_payment: "Awaiting payment",
  paid: "Paid",
  fulfilling: "Packing",
  shipped: "Shipped",
  delivered: "Delivered",
  cancelled: "Cancelled",
  refunded: "Refunded",
};

const tones: Record<OrderStatus, string> = {
  pending_payment: "bg-amber-100 text-amber-900 dark:bg-amber-500/15 dark:text-amber-300",
  paid: "bg-sky-100 text-sky-900 dark:bg-sky-500/15 dark:text-sky-300",
  fulfilling: "bg-violet-100 text-violet-900 dark:bg-violet-500/15 dark:text-violet-300",
  shipped: "bg-indigo-100 text-indigo-900 dark:bg-indigo-500/15 dark:text-indigo-300",
  delivered: "bg-emerald-100 text-emerald-900 dark:bg-emerald-500/15 dark:text-emerald-300",
  cancelled: "bg-muted text-muted-foreground",
  refunded: "bg-rose-100 text-rose-900 dark:bg-rose-500/15 dark:text-rose-300",
};

export const statusLabel = (status: OrderStatus) => labels[status];

export function OrderStatusBadge({ status, className }: { status: OrderStatus; className?: string }) {
  return (
    <Badge variant="secondary" className={cn("border-transparent", tones[status], className)}>
      {labels[status]}
    </Badge>
  );
}

const steps: OrderStatus[] = ["pending_payment", "paid", "fulfilling", "shipped", "delivered"];

/** Progress of an order along the normal path; cancelled and refunded orders show only their badge. */
export function OrderProgress({ status }: { status: OrderStatus }) {
  const reached = steps.indexOf(status);
  if (reached < 0) return <OrderStatusBadge status={status} />;
  return (
    <ol className="grid grid-cols-5 gap-2 text-xs">
      {steps.map((step, index) => (
        <li key={step} className="space-y-2">
          <div className={cn("h-1.5 rounded-full bg-muted", index <= reached && "bg-primary")} />
          <span className={index <= reached ? "font-medium" : "text-muted-foreground"}>{labels[step]}</span>
        </li>
      ))}
    </ol>
  );
}
