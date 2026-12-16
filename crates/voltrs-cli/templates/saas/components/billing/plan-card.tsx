import type { ReactNode } from "react";
import type { Interval, PlanView } from "@volt/api";
import { Check } from "lucide-react";

import { monthlyPrice } from "@/components/billing/format";
import { BorderBeam } from "@/components/ui/border-beam";
import { cn } from "@/lib/utils";

/** One plan with its price and features; the highlighted plan gets a moving border. */
export function PlanCard({ plan, interval, children }: { plan: PlanView; interval: Interval; children: ReactNode }) {
  return (
    <div
      className={cn(
        "relative flex flex-col overflow-hidden rounded-2xl border bg-card/60 p-6",
        plan.highlighted && "border-brand/40 bg-card",
      )}
    >
      {plan.highlighted && (
        <span data-motion="decorative">
          <BorderBeam size={120} duration={8} colorFrom="var(--brand)" colorTo="#38bdf8" />
        </span>
      )}
      <div className="flex items-center justify-between">
        <h3 className="font-medium">{plan.name}</h3>
        {plan.highlighted && <span className="rounded-full bg-brand/15 px-2 py-0.5 text-xs text-brand">Popular</span>}
      </div>
      <p className="mt-1 text-sm text-muted-foreground">{plan.description}</p>
      <p className="mt-6 flex items-baseline gap-1">
        <span className="text-4xl font-semibold tracking-tight tabular-nums">{monthlyPrice(plan, interval)}</span>
        <span className="text-sm text-muted-foreground">/ month</span>
      </p>
      <ul className="mt-6 flex-1 space-y-2 text-sm">
        {plan.features.map((feature) => (
          <li key={feature} className="flex items-center gap-2">
            <Check className="size-4 text-brand" />
            {feature}
          </li>
        ))}
      </ul>
      <div className="mt-8">{children}</div>
    </div>
  );
}
