"use client";

import { useState } from "react";

import releases from "@/content/changelog.json";

const plain = (html: string) => html.replace(/<[^>]+>/g, "");

/** Every release from CHANGELOG.md, with a search over the entries. */
export function ChangelogList() {
  const [q, setQ] = useState("");
  const shown = (releases as { version: string; items: string[] }[])
    .map((r) => ({ ...r, items: q ? r.items.filter((i) => plain(i).toLowerCase().includes(q.toLowerCase())) : r.items }))
    .filter((r) => r.items.length);
  return (
    <div className="grid gap-10 lg:grid-cols-[200px_minmax(0,1fr)]">
      <aside className="lg:sticky lg:top-28 lg:self-start">
        <input value={q} onChange={(e) => setQ(e.target.value)} placeholder="Search entries" aria-label="Search the changelog" className="h-10 w-full rounded-full border border-white/15 bg-black/40 px-4 text-sm outline-none focus:border-volt" />
        <nav className="mt-5 flex flex-wrap gap-2 lg:flex-col lg:gap-1" aria-label="Releases">
          {shown.map((r) => <a key={r.version} href={`#v-${r.version}`} className="rounded-lg px-3 py-1.5 font-mono text-sm text-white/60 hover:bg-white/5 hover:text-white">{r.version} <span className="text-white/30">{r.items.length}</span></a>)}
        </nav>
      </aside>
      <div className="space-y-16">
        {shown.length === 0 && <p className="text-white/50">No entry mentions “{q}”.</p>}
        {shown.map((r) => (
          <section key={r.version} id={`v-${r.version}`} className="scroll-mt-28">
            <h2 className="flex items-center gap-3 text-3xl font-semibold tracking-tight">
              <span className={`size-2.5 rounded-full ${r.version === "Unreleased" ? "bg-white/40" : "bg-volt shadow-[0_0_12px_#ffd60a]"}`} />
              {r.version}
            </h2>
            <ul className="mt-6 space-y-4 border-l border-white/10 pl-6 text-white/70 [&_a]:text-volt-soft [&_a]:underline [&_code]:rounded [&_code]:bg-white/[.07] [&_code]:px-1 [&_code]:font-mono [&_code]:text-[0.86em] [&_code]:text-white">
              {r.items.map((i, n) => <li key={n} className="leading-7" dangerouslySetInnerHTML={{ __html: i }} />)}
            </ul>
          </section>
        ))}
      </div>
    </div>
  );
}
