"use client";

import { useState } from "react";

import { DemoFrame, parsePath, type ServerEvent, useDemo } from "@/components/demo/kit";
import { Dashboard, Settings } from "../fullstack/app-pages";
import { accountEvents, AccountRoutes } from "../fullstack/index";
import { AppShell, SiteBar } from "../fullstack/shell";
import { type Accounts, seedAccounts } from "../fullstack/state";
import { Billing, PlanCards, StripePage } from "./billing";
import { PLANS, seedTeam, type Team } from "./data";
import { Members } from "./team";

const NAV: [string, string][] = [["/dashboard", "Dashboard"], ["/teams/acme-inc", "Team"], ["/settings", "Settings"]];

function Landing({ a }: { a: Accounts }) {
  const { go } = useDemo();
  const [yearly, setYearly] = useState(false);
  return (
    <>
      <SiteBar brand="Acme" a={a} links={[["/#features", "Features"], ["/#pricing", "Pricing"]]} />
      <section className="relative overflow-hidden px-6 py-20 text-center">
        <div aria-hidden className="absolute inset-0 bg-[radial-gradient(70%_70%_at_50%_0%,rgba(59,130,246,.35),rgba(139,92,246,.25)_40%,transparent)]" />
        <div className="relative">
          <span className="rounded-full border border-white/15 px-3 py-1 text-xs text-zinc-300">Teams · Stripe billing · Rust server</span>
          <h1 className="mx-auto mt-6 max-w-xl text-4xl font-semibold tracking-tight @3xl:text-6xl">The SaaS for <span className="rounded-lg bg-violet-500 px-2 whitespace-nowrap">your team</span></h1>
          <p className="mx-auto mt-4 max-w-md text-zinc-400">Accounts, teams with roles and invitations, plans with seat limits and Stripe subscriptions, ready on the first commit.</p>
          <div className="mt-8 flex justify-center gap-3">
            <button type="button" className="rounded-md bg-violet-500 px-4 py-2 text-sm font-medium" onClick={() => go("/sign-in?next=/teams/acme-inc")}>Start for free</button>
            <button type="button" className="rounded-md border border-white/15 px-4 py-2 text-sm" onClick={() => go("/pricing")}>See pricing</button>
          </div>
        </div>
      </section>
      <section className="px-6 pb-12">
        <div className="mb-4 flex justify-center">
          <div className="flex rounded-full border border-white/15 p-0.5 text-sm">
            {[false, true].map((y) => <button key={String(y)} type="button" onClick={() => setYearly(y)} className={`rounded-full px-3 py-1 ${yearly === y ? "bg-violet-500 text-white" : "text-zinc-400"}`}>{y ? "Yearly" : "Monthly"}</button>)}
          </div>
        </div>
        <PlanCards yearly={yearly} onPick={() => go("/sign-in?next=/teams/acme-inc/billing")} />
      </section>
    </>
  );
}

function Routes({ full, a, set, team, setTeam }: { full: string; a: Accounts; set: (a: Accounts) => void; team: Team; setTeam: (t: Team) => void }) {
  const { go, log } = useDemo();
  const { path, query } = parsePath(full);
  if (path.startsWith("/stripe/")) {
    const plan = PLANS.find((p) => p.id === query.get("plan"));
    const yearly = query.get("yearly") === "1";
    return (
      <StripePage kind={path.endsWith("checkout") ? "checkout" : "portal"} plan={plan} yearly={yearly} onPaid={() => {
        if (plan) {
          setTeam({ ...team, plan: plan.id });
          log({ kind: "webhook", name: "POST /api/stripe/webhook", detail: `customer.subscription.updated → ${plan.name}, signature verified`, file: "server/modules/billing" });
        }
        go(`/teams/${team.slug}/billing`);
      }} />
    );
  }
  const shared = AccountRoutes({ brand: "Acme", full, a, set });
  if (shared) return shared;
  const signOut = () => { set({ ...a, me: null }); log({ kind: "action", name: "sign_out" }); go("/"); };
  const page =
    path === `/teams/${team.slug}/billing` ? <Billing team={team} /> :
    path.startsWith("/teams") ? <Members team={team} set={setTeam} /> :
    path === "/settings" ? <Settings a={a} set={set} /> :
    path === "/dashboard" ? <Dashboard a={a} set={set} /> : null;
  if (path === "/pricing") return <Landing a={a} />;
  if (!page) return <Landing a={a} />;
  return <AppShell brand="Acme" a={a} nav={NAV} onSignOut={signOut}>{page}</AppShell>;
}

/** The `saas` template: teams, invitations, plans with seat limits and Stripe. */
export default function SaasDemo() {
  const [a, set] = useState<Accounts>(seedAccounts);
  const [team, setTeam] = useState<Team>(seedTeam);
  const enter = (full: string): ServerEvent[] => {
    const { path } = parsePath(full);
    const guards = accountEvents(full, a);
    if (path.startsWith("/teams") && a.me) return [{ kind: "guard", name: "signed_in, team member", detail: "passed" }, { kind: "loader", name: path.endsWith("billing") ? "billing" : "team", detail: `team ${team.slug}`, file: "server/modules/teams" }];
    if (path === "/pricing" || path === "/") return [{ kind: "loader", name: path === "/" ? "home" : "pricing", detail: "plans from the PLANS table", file: "server/modules/billing" }];
    return guards;
  };
  return <DemoFrame app="saas" start="/" dark onNavigate={enter} render={(full) => <Routes full={full} a={a} set={set} team={team} setTeam={setTeam} />} />;
}

