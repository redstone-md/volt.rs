import { useState } from "react";
import type { Interval, PageProps } from "@volt/api";

import { formatDate } from "@/components/billing/format";
import { IntervalSwitch } from "@/components/billing/interval-switch";
import { PlanButton } from "@/components/billing/plan-button";
import { PlanCard } from "@/components/billing/plan-card";
import { SettingsSection } from "@/components/settings/section";
import { TeamHeader } from "@/components/teams/team-header";

export const metadata = { title: "Billing" };

export default function BillingPage({ data, searchParams }: PageProps<"/teams/[slug]/billing">) {
  const { team, plan, role } = data;
  const [interval, setInterval] = useState<Interval>("month");
  const subscription = team.subscription;
  const subscribed = Boolean(subscription.subscriptionId);
  const owner = role === "owner";
  return (
    <>
      <TeamHeader team={team} />
      <div className="grid grid-cols-1 gap-6">
        {searchParams.checkout === "success" && (
          <p className="rounded-md border border-brand/40 p-3 text-sm">
            Thanks! Stripe confirms payments in a few seconds; refresh if the plan has not changed yet.
          </p>
        )}
        {data.testMode && (
          <p className="rounded-md border border-dashed p-3 text-sm text-muted-foreground">
            Stripe is not configured, so plan buttons switch the plan directly. This only works in development.
          </p>
        )}
        <SettingsSection title="Current plan" description="Seats count members and pending invitations.">
          <div className="flex flex-wrap items-center gap-x-10 gap-y-4">
            <div>
              <p className="text-2xl font-semibold">{plan.name}</p>
              <p className="text-sm text-muted-foreground">
                {subscription.status || "free"}
                {subscription.currentPeriodEnd && ` · renews ${formatDate(subscription.currentPeriodEnd)}`}
              </p>
            </div>
            <div className="min-w-48 flex-1">
              <div className="flex justify-between text-sm">
                <span>Seats</span>
                <span className="tabular-nums">
                  {data.seatsUsed} / {plan.seats}
                </span>
              </div>
              <div className="mt-2 h-2 overflow-hidden rounded-full bg-muted">
                <div className="h-full bg-brand" style={{ width: `${Math.min(100, (data.seatsUsed / plan.seats) * 100)}%` }} />
              </div>
            </div>
            {owner && subscribed && data.stripeEnabled && (
              <div className="w-48">
                <PlanButton slug={team.slug} label="Manage billing" variant="outline" />
              </div>
            )}
          </div>
        </SettingsSection>
        <div className="flex flex-wrap items-center justify-between gap-4">
          <h2 className="text-lg font-semibold">Plans</h2>
          <IntervalSwitch value={interval} onChange={setInterval} />
        </div>
        <div className="grid gap-4 md:grid-cols-3">
          {data.plans.map((option) => (
            <PlanCard key={option.id} plan={option} interval={interval}>
              {option.id === plan.id ? (
                <p className="py-2 text-center text-sm text-muted-foreground">Current plan</p>
              ) : owner ? (
                <PlanButton
                  slug={team.slug}
                  plan={option.id}
                  interval={interval}
                  label={subscribed ? "Change in portal" : `Switch to ${option.name}`}
                  variant={option.highlighted ? "default" : "outline"}
                />
              ) : (
                <p className="py-2 text-center text-sm text-muted-foreground">Only the owner changes plans</p>
              )}
            </PlanCard>
          ))}
        </div>
      </div>
    </>
  );
}
