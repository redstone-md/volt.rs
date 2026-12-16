import type { ReactNode } from "react";

import { DLink, parsePath, useDemo } from "@/components/demo/kit";
import { Button, Mark } from "@/components/demo/ui";
import { type Accounts, current, initials } from "./state";

/** Public pages: top bar with sign-in links. */
export function SiteBar({ brand, a, links = [], right }: { brand: string; a: Accounts; links?: [string, string][]; right?: ReactNode }) {
  const me = current(a);
  return (
    <header className="sticky top-0 z-10 flex h-14 items-center gap-4 border-b whitespace-nowrap @2xl:gap-6 border-white/10 bg-[#09090b]/80 px-5 text-sm backdrop-blur">
      <DLink to="/"><Mark name={brand} /></DLink>
      {links.map(([href, label]) => <DLink key={href} to={href} className="hidden text-zinc-400 hover:text-white @2xl:block">{label}</DLink>)}
      <span className="ml-auto flex items-center gap-2 @md:gap-3">
        {right}
        {me ? (
          <DLink to="/dashboard" className="rounded-md bg-violet-500 px-3 py-1.5 font-medium text-white">Dashboard</DLink>
        ) : (
          <>
            <DLink to="/sign-in" className="hidden text-zinc-300 hover:text-white @md:block">Sign in</DLink>
            <DLink to="/sign-up" className="rounded-md bg-violet-500 px-3 py-1.5 font-medium text-white"><span className="@md:hidden">Sign up</span><span className="hidden @md:inline">Get started</span></DLink>
          </>
        )}
      </span>
    </header>
  );
}

/** Signed-in pages: sidebar with the sections of the app and the account at the bottom. */
export function AppShell({ brand, a, nav, onSignOut, children }: { brand: string; a: Accounts; nav: [string, string][]; onSignOut: () => void; children: ReactNode }) {
  const { path: full } = useDemo();
  const { path } = parsePath(full);
  const me = current(a)!;
  const items = me.role === "admin" ? nav : nav.filter(([href]) => !href.startsWith("/admin"));
  return (
    <div className="flex min-h-[640px] flex-col @3xl:flex-row">
      <aside className="flex flex-col border-b border-white/10 p-3 @3xl:w-56 @3xl:shrink-0 @3xl:border-r @3xl:border-b-0">
        <DLink to="/" className="px-2 py-1.5"><Mark name={brand} /></DLink>
        <nav className="mt-3 flex flex-wrap gap-1 @3xl:flex-col">
          {items.map(([href, label]) => (
            <DLink key={href} to={href} className={`rounded-md px-2.5 py-2 text-sm ${path === href || (href !== "/dashboard" && path.startsWith(href)) ? "bg-white/10 text-white" : "text-zinc-400 hover:bg-white/5 hover:text-white"}`}>
              {label}
            </DLink>
          ))}
        </nav>
        <div className="mt-auto hidden items-center gap-2 border-t border-white/10 px-2 pt-3 @3xl:flex">
          <span className="grid size-8 place-items-center rounded-full bg-white/10 text-xs">{initials(me.name)}</span>
          <span className="min-w-0 flex-1 text-xs"><span className="block truncate text-white">{me.name}</span><span className="block truncate text-zinc-500">{me.email}</span></span>
          <Button tone="dark" variant="ghost" className="h-8 px-2" onClick={onSignOut} aria-label="Sign out">⏻</Button>
        </div>
      </aside>
      <main className="min-w-0 flex-1 p-5 @3xl:p-8">{children}</main>
    </div>
  );
}

export function PageTitle({ title, sub, right }: { title: string; sub?: string; right?: ReactNode }) {
  return (
    <div className="mb-6 flex flex-wrap items-start justify-between gap-3">
      <div>
        <h2 className="text-2xl font-semibold tracking-tight">{title}</h2>
        {sub && <p className="mt-1 text-sm text-zinc-400">{sub}</p>}
      </div>
      {right}
    </div>
  );
}
