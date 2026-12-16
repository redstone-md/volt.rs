import { useState } from "react";
import type { Interval, PlanView } from "@volt/api";
import Link from "volt-rs/link";

import { IntervalSwitch } from "@/components/billing/interval-switch";
import { PlanCard } from "@/components/billing/plan-card";
import { Button } from "@/components/ui/button";

/** The public plans. Paying happens per team, so the buttons lead to sign-up or to the teams page. */
export function PricingTable({ plans, signedIn }: { plans: PlanView[]; signedIn: boolean }) {
  const [interval, setInterval] = useState<Interval>("month");
  return (
    <div className="flex flex-col items-center gap-10">
      <IntervalSwitch value={interval} onChange={setInterval} />
      <div className="grid w-full gap-4 md:grid-cols-3">
        {plans.map((plan) => (
          <PlanCard key={plan.id} plan={plan} interval={interval}>
            <Button asChild className="w-full" variant={plan.highlighted ? "default" : "outline"}>
              <Link href={signedIn ? "/teams" : `/sign-up?next=/teams`}>
                {plan.monthly === 0 ? "Start for free" : `Choose ${plan.name}`}
              </Link>
            </Button>
          </PlanCard>
        ))}
      </div>
    </div>
  );
}
