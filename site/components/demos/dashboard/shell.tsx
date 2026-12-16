import type { ReactNode } from "react";

import { DLink, parsePath, useDemo } from "@/components/demo/kit";
import type { Status } from "./data";

const LINKS: [string, string, string][] = [["/", "Overview", "▦"], ["/orders", "Orders", "▤"], ["/about", "About", "ⓘ"]];

export function Shell({ children }: { children: ReactNode }) {
  const { path: full } = useDemo();
  const { path } = parsePath(full);
  const active = (href: string) => (href === "/" ? path === "/" : path.startsWith(href));
  return (
    <div className="flex min-h-[640px] flex-col @3xl:flex-row">
      <aside className="border-b border-zinc-200 bg-zinc-50 p-3 @3xl:w-56 @3xl:shrink-0 @3xl:border-r @3xl:border-b-0">
        <p className="px-2 py-1.5 font-semibold">⚡ dashboard</p>
        <nav className="mt-2 flex gap-1 @3xl:flex-col">
          {LINKS.map(([href, label, icon]) => (
            <DLink key={href} to={href} className={`flex items-center gap-2.5 rounded-md px-2.5 py-2 text-sm ${active(href) ? "bg-zinc-200/70 font-medium" : "text-zinc-600 hover:bg-zinc-100"}`}>
              <span className="w-4 text-center text-zinc-400">{icon}</span>
              {label}
            </DLink>
          ))}
        </nav>
      </aside>
      <main className="min-w-0 flex-1 p-5 @3xl:p-8">{children}</main>
    </div>
  );
}

const TONE: Record<Status, string> = { pending: "bg-amber-100 text-amber-800", paid: "bg-emerald-100 text-emerald-800", shipped: "bg-sky-100 text-sky-800", refunded: "bg-zinc-100 text-zinc-600" };

export function StatusBadge({ status }: { status: Status }) {
  return <span className={`rounded-full px-2 py-0.5 text-xs font-medium capitalize ${TONE[status]}`}>{status}</span>;
}
