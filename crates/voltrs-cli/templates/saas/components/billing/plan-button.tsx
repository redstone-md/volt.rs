import { changePlan, openBillingPortal, type BillingRedirect, type Interval } from "@volt/api";
import { useAction } from "volt-rs/actions";

import { Button } from "@/components/ui/button";

interface PlanButtonProps {
  slug: string;
  /** A plan id to switch to; without one the button opens the Stripe customer portal. */
  plan?: string;
  interval?: Interval;
  label: string;
  variant?: "default" | "outline";
}

/** Runs a billing action and follows the Stripe page it returns, which lives on another origin. */
export function PlanButton({ slug, plan, interval = "month", label, variant = "default" }: PlanButtonProps) {
  const change = useAction(changePlan);
  const portal = useAction(openBillingPortal);
  const pending = change.pending || portal.pending;
  const error = (change.error ?? portal.error) as Error | undefined;
  const submit = async () => {
    const result: BillingRedirect = plan ? await change.run({ slug, plan, interval }) : await portal.run({ slug });
    if (result.url) window.location.assign(result.url);
  };
  return (
    <div className="grid gap-2">
      <Button type="button" variant={variant} disabled={pending} className="w-full" onClick={() => submit().catch(() => {})}>
        {label}
      </Button>
      {error && <p className="text-xs text-destructive">{error.message}</p>}
    </div>
  );
}
