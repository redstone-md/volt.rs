import type { Interval } from "@volt/api";

import { cn } from "@/lib/utils";

/** Monthly or yearly billing, as a two-button toggle. */
export function IntervalSwitch({ value, onChange }: { value: Interval; onChange: (value: Interval) => void }) {
  const options: { value: Interval; label: string }[] = [
    { value: "month", label: "Monthly" },
    { value: "year", label: "Yearly · 2 months free" },
  ];
  return (
    <div role="radiogroup" aria-label="Billing period" className="inline-flex rounded-full border bg-card/60 p-1 text-sm">
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          role="radio"
          aria-checked={value === option.value}
          onClick={() => onChange(option.value)}
          className={cn(
            "rounded-full px-4 py-1.5 text-muted-foreground transition",
            value === option.value && "bg-primary text-primary-foreground",
          )}
        >
          {option.label}
        </button>
      ))}
    </div>
  );
}
