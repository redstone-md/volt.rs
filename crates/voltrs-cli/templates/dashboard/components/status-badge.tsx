import type { Status } from "@volt/api";

import { cn } from "@/lib/utils";

const styles: Record<Status, string> = {
  pending: "bg-amber-100 text-amber-900 dark:bg-amber-950 dark:text-amber-200",
  paid: "bg-emerald-100 text-emerald-900 dark:bg-emerald-950 dark:text-emerald-200",
  shipped: "bg-sky-100 text-sky-900 dark:bg-sky-950 dark:text-sky-200",
  refunded: "bg-muted text-muted-foreground",
};

export const statuses = Object.keys(styles) as Status[];

export function StatusBadge({ status }: { status: Status }) {
  return (
    <span className={cn("inline-flex rounded-full px-2 py-0.5 text-xs font-medium capitalize", styles[status])}>
      {status}
    </span>
  );
}
