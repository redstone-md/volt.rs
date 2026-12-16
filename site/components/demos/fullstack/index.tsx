"use client";

import { useState } from "react";

import { DemoFrame, DLink, parsePath, type ServerEvent, useDemo } from "@/components/demo/kit";
import { Card } from "@/components/demo/ui";
import { AdminUsers, Dashboard, Settings } from "./app-pages";
import { OAuthConsent, SignIn, SignUp } from "./auth-pages";
import { AppShell, SiteBar } from "./shell";
import { type Accounts, current, type Provider, seedAccounts } from "./state";

const NAV: [string, string][] = [["/dashboard", "Dashboard"], ["/settings", "Settings"], ["/admin/users", "Admin"]];
const GUARDED = ["/dashboard", "/settings", "/admin", "/teams", "/account"];

export const guarded = (path: string) => GUARDED.some((g) => path === g || path.startsWith(`${g}/`));

/** Pages shared by fullstack, saas and store: sign-in, sign-up, OAuth and the email link. Null for other paths. */
export function AccountRoutes({ brand, full, a, set }: { brand: string; full: string; a: Accounts; set: (a: Accounts) => void }) {
  const { path, query } = parsePath(full);
  const next = query.get("next") ?? "/dashboard";
  if (path === "/sign-in" || (guarded(path) && !a.me)) return <SignIn brand={brand} a={a} set={set} next={path === "/sign-in" ? next : full} />;
  if (path === "/sign-up") return <SignUp brand={brand} a={a} set={set} next={next} />;
  const oauth = path.match(/^\/oauth\/(github|google|discord)$/);
  if (oauth) return <OAuthConsent brand={brand} a={a} set={set} next={next} provider={oauth[1] as Provider} />;
  if (path === "/verify-email") {
    return (
      <div className="grid min-h-[640px] place-items-center p-6">
        <Card tone="dark" className="max-w-sm p-6 text-center">
          <h1 className="text-xl font-semibold">Email confirmed</h1>
          <p className="mt-2 text-sm text-zinc-400">The link is spent; opening it again shows an error instead.</p>
          <DLink to="/dashboard" className="mt-5 inline-block rounded-md bg-violet-500 px-4 py-2 text-sm font-medium text-white">Back to the dashboard</DLink>
        </Card>
      </div>
    );
  }
  return null;
}

export function accountEvents(full: string, a: Accounts): ServerEvent[] {
  const { path } = parsePath(full);
  if (guarded(path) && !a.me) return [{ kind: "guard", name: "signed_in", detail: "no session: sign-in page with ?next", file: "server/modules/auth/guards.rs" }];
  if (path.startsWith("/admin")) return [{ kind: "guard", name: "signed_in, admin", detail: current(a)?.role === "admin" ? "passed" : "403" }];
  return [];
}

function Landing({ a }: { a: Accounts }) {
  const { go } = useDemo();
  return (
    <>
      <SiteBar brand="Acme" a={a} links={[["/#features", "Features"], ["/#stack", "Stack"]]} />
      <section className="relative overflow-hidden px-6 py-24 text-center">
        <div aria-hidden className="absolute inset-0 bg-[radial-gradient(60%_60%_at_50%_0%,rgba(139,92,246,.45),transparent)]" />
        <div className="relative">
          <span className="rounded-full border border-white/15 px-3 py-1 text-xs text-zinc-300">Rust server · React pages · ~20 MB of memory</span>
          <h1 className="mx-auto mt-6 max-w-xl text-4xl font-semibold tracking-tight @3xl:text-6xl">Ship accounts on day one</h1>
          <p className="mx-auto mt-4 max-w-md text-zinc-400">Sign-up, OAuth, email links, sessions and an admin area, on the database you already run.</p>
          <div className="mt-8 flex justify-center gap-3">
            <button type="button" className="rounded-md bg-violet-500 px-4 py-2 text-sm font-medium" onClick={() => go("/sign-up")}>Create an account</button>
            <button type="button" className="rounded-md border border-white/15 px-4 py-2 text-sm" onClick={() => go("/sign-in")}>Sign in</button>
          </div>
        </div>
      </section>
      <section className="grid gap-3 px-6 pb-12 @3xl:grid-cols-3">
        {["Email and password with Argon2", "GitHub, Google, Discord with PKCE", "Verification and reset emails", "Sessions per device, revocable", "Admin area with roles", "SQLite, Postgres, MySQL, MongoDB"].map((f) => (
          <Card key={f} tone="dark" className="p-4 text-sm text-zinc-300">{f}</Card>
        ))}
      </section>
    </>
  );
}

/** The `fullstack` template: accounts, OAuth, email links, settings and admin. */
export default function FullstackDemo() {
  const [a, set] = useState<Accounts>(seedAccounts);
  const signOut = (go: (p: string) => void, log: (e: ServerEvent) => void) => { set({ ...a, me: null, devices: a.devices.filter((d) => !d.current) }); log({ kind: "action", name: "sign_out", detail: "session row deleted" }); go("/"); };
  return (
    <DemoFrame
      app="fullstack"
      start="/"
      dark
      onNavigate={(full) => accountEvents(full, a)}
      render={(full) => <Routes full={full} a={a} set={set} signOut={signOut} />}
    />
  );
}

function Routes({ full, a, set, signOut }: { full: string; a: Accounts; set: (a: Accounts) => void; signOut: (go: (p: string) => void, log: (e: ServerEvent) => void) => void }) {
  const { go, log } = useDemo();
  const shared = AccountRoutes({ brand: "Acme", full, a, set });
  if (shared) return shared;
  const { path } = parsePath(full);
  const page = path === "/settings" ? <Settings a={a} set={set} /> : path.startsWith("/admin") ? <AdminUsers a={a} set={set} /> : path === "/dashboard" ? <Dashboard a={a} set={set} /> : null;
  if (!page) return <Landing a={a} />;
  if (path.startsWith("/admin") && current(a)?.role !== "admin") {
    return <AppShell brand="Acme" a={a} nav={NAV} onSignOut={() => signOut(go, log)}><h1 className="text-2xl font-semibold">403</h1><p className="mt-2 text-zinc-400">Only admins can open this page.</p></AppShell>;
  }
  return <AppShell brand="Acme" a={a} nav={NAV} onSignOut={() => signOut(go, log)}>{page}</AppShell>;
}
