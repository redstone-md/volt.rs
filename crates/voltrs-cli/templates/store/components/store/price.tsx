import type { Money } from "@volt/api";

import { formatMoney } from "@/lib/money";
import { cn } from "@/lib/utils";

/** A price, with the old price struck through when the item is on sale. */
export function Price({ price, compareAt, currency, className }: { price: Money; compareAt?: Money | null; currency: string; className?: string }) {
  const sale = compareAt && compareAt.minor > price.minor;
  return (
    <span className={cn("inline-flex items-baseline gap-2 tabular-nums", className)}>
      <span className={cn("font-semibold", sale && "text-rose-600 dark:text-rose-400")}>{formatMoney(price, currency)}</span>
      {sale && <s className="text-sm text-muted-foreground">{formatMoney(compareAt, currency)}</s>}
    </span>
  );
}
