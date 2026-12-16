import { useState } from "react";

import { useDemo } from "@/components/demo/kit";
import { Badge, Button, Card } from "@/components/demo/ui";
import { PageTitle } from "../fullstack/shell";
import { type Plan, PLANS, price, type Team } from "./data";
import { Tabs } from "./team";

export function PlanCards({ yearly, current, onPick }: { yearly: boolean; current?: Plan["id"]; onPick: (p: Plan) => void }) {
  return (
    <div className="grid gap-3 @3xl:grid-cols-3">
      {PLANS.map((p) => (
        <Card key={p.id} tone="dark" className={`flex flex-col p-5 ${p.id === "pro" ? "border-violet-400/50" : ""}`}>
          <div className="flex items-center justify-between"><p className="font-semibold">{p.name}</p>{p.id === "pro" && <Badge color="violet">Popular</Badge>}</div>
          <p className="mt-1 text-sm text-zinc-400">{p.blurb}</p>
          <p className="mt-4"><span className="text-3xl font-semibold">${price(p, yearly)}</span><span className="text-sm text-zinc-400"> / {yearly ? "year" : "month"}</span></p>
          <ul className="mt-4 space-y-1.5 text-sm text-zinc-300">{p.perks.map((x) => <li key={x}>✓ {x}</li>)}</ul>
          <Button tone="dark" variant={p.id === current ? "outline" : "primary"} className="mt-5" disabled={p.id === current} onClick={() => onPick(p)}>
            {p.id === current ? "Current plan" : current ? `Switch to ${p.name}` : p.monthly ? "Start trial" : "Start for free"}
          </Button>
        </Card>
      ))}
    </div>
  );
}

export function Billing({ team }: { team: Team }) {
  const { go, log } = useDemo();
  const [yearly, setYearly] = useState(false);
  const plan = PLANS.find((p) => p.id === team.plan)!;
  const used = team.members.length + team.invites.length;
  return (
    <>
      <PageTitle title={team.name} sub={`/teams/${team.slug}`} right={<Badge color="violet">{plan.name} plan</Badge>} />
      <Tabs team={team} tab="billing" />
      <Card tone="dark" className="grid gap-4 p-5 @3xl:grid-cols-[1fr_2fr] @3xl:items-center">
        <div><p className="text-sm text-zinc-400">Current plan</p><p className="text-2xl font-semibold">{plan.name}</p></div>
        <div>
          <div className="flex justify-between text-sm"><span>Seats</span><span>{used} / {plan.seats}</span></div>
          <div className="mt-2 h-2 rounded-full bg-white/10"><div className="h-full rounded-full bg-violet-400 transition-all" style={{ width: `${Math.min(100, (used / plan.seats) * 100)}%` }} /></div>
          {plan.monthly > 0 && <button type="button" className="mt-3 text-sm text-zinc-400 underline" onClick={() => { log({ kind: "action", name: "open_billing_portal", detail: "Stripe customer portal session", file: "server/modules/billing" }); go(`/stripe/portal?team=${team.slug}`); }}>Manage billing</button>}
        </div>
      </Card>
      <div className="mt-6 mb-4 flex items-center justify-between">
        <p className="font-semibold">Plans</p>
        <div className="flex rounded-full border border-white/15 p-0.5 text-sm">
          {[false, true].map((y) => <button key={String(y)} type="button" onClick={() => setYearly(y)} className={`rounded-full px-3 py-1 ${yearly === y ? "bg-violet-500 text-white" : "text-zinc-400"}`}>{y ? "Yearly · 2 months free" : "Monthly"}</button>)}
        </div>
      </div>
      <PlanCards yearly={yearly} current={plan.id} onPick={(p) => {
        log({ kind: "action", name: "change_plan", detail: p.monthly ? `Stripe Checkout session for ${p.name}` : "downgrade at period end", file: "server/modules/billing" });
        go(`/stripe/checkout?plan=${p.id}&yearly=${yearly ? 1 : 0}`);
      }} />
    </>
  );
}

/** Stand-in for Stripe's hosted Checkout and portal pages. */
export function StripePage({ kind, plan, yearly, onPaid }: { kind: "checkout" | "portal"; plan?: Plan; yearly: boolean; onPaid: () => void }) {
  return (
    <div className="grid min-h-[640px] place-items-center bg-zinc-100 p-6 text-zinc-900">
      <div className="w-full max-w-sm rounded-xl border border-zinc-200 bg-white p-6 shadow-sm">
        <p className="text-sm text-zinc-500">Stripe {kind === "checkout" ? "Checkout" : "customer portal"} · test mode</p>
        {kind === "checkout" && plan ? (
          <>
            <h2 className="mt-2 text-xl font-semibold">Acme · {plan.name}</h2>
            <p className="mt-1 text-3xl font-semibold">${price(plan, yearly)}<span className="text-base font-normal text-zinc-500"> / {yearly ? "year" : "month"}</span></p>
            <div className="mt-5 rounded-md border border-zinc-200 px-3 py-2 font-mono text-sm text-zinc-500">4242 4242 4242 4242 · 12/34 · 123</div>
            <button type="button" onClick={onPaid} className="mt-4 h-10 w-full rounded-md bg-indigo-600 text-sm font-medium text-white hover:bg-indigo-500">{plan.monthly ? "Subscribe" : "Confirm"}</button>
          </>
        ) : (
          <>
            <h2 className="mt-2 text-xl font-semibold">Acme Inc</h2>
            <p className="mt-2 text-sm text-zinc-500">Invoices, payment method and cancellation live here, hosted by Stripe.</p>
            <button type="button" onClick={onPaid} className="mt-5 h-10 w-full rounded-md border border-zinc-200 text-sm font-medium">Return to Acme</button>
          </>
        )}
        <p className="mt-4 text-xs text-zinc-400">This page stands in for Stripe&apos;s own.</p>
      </div>
    </div>
  );
}
