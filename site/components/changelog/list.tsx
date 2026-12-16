"use client";

import { useEffect, useState } from "react";

import releases from "@/content/changelog.json";

type Release = { version: string; date: string | null; items: string[] };
const plain = (html: string) => html.replace(/<[^>]+>/g, "");
const day = (iso: string) => new Date(`${iso}T00:00:00Z`).toLocaleDateString("en-GB", { day: "numeric", month: "long", year: "numeric", timeZone: "UTC" });

/** Every release from CHANGELOG.md, with a search over the entries and the release in view marked in the sidebar. */
export function ChangelogList() {
  const [q, setQ] = useState("");
  const [active, setActive] = useState<string | null>(null);
  const shown = (releases as Release[])
    .map((r) => ({ ...r, items: q ? r.items.filter((i) => plain(i).toLowerCase().includes(q.toLowerCase())) : r.items }))
    .filter((r) => r.items.length);
  const ids = shown.map((r) => r.version).join(",");
  useEffect(() => {
    const seen = new Map<string, boolean>();
    const io = new IntersectionObserver(
      (entries) => {
        for (const e of entries) seen.set(e.target.id.slice(2), e.isIntersecting);
        const first = shown.find((r) => seen.get(r.version));
        if (first) setActive(first.version);
      },
      { rootMargin: "-120px 0px -55% 0px" },
    );
    for (const r of shown) {
      const el = document.getElementById(`v-${r.version}`);
      if (el) io.observe(el);
    }
    return () => io.disconnect();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [ids]);
  return (
    <div className="grid grid-cols-1 gap-10 lg:grid-cols-[200px_minmax(0,1fr)]">
      <aside className="sticky top-20 z-20 -mx-5 bg-ink/90 px-5 py-3 backdrop-blur lg:top-28 lg:mx-0 lg:self-start lg:bg-transparent lg:p-0 lg:backdrop-blur-none">
        <input value={q} onChange={(e) => setQ(e.target.value)} placeholder="Search entries" aria-label="Search the changelog" className="h-10 w-full rounded-full border border-white/15 bg-black/40 px-4 text-sm outline-none focus:border-volt focus-visible:outline-none" />
        <nav className="mt-3 flex gap-1 overflow-x-auto [scrollbar-width:none] lg:mt-5 lg:flex-col" aria-label="Releases">
          {shown.map((r) => (
            <a key={r.version} href={`#v-${r.version}`} aria-current={active === r.version ? "location" : undefined} className={`flex shrink-0 items-center justify-between rounded-lg px-3 py-1.5 font-mono text-sm transition ${active === r.version ? "bg-white/10 text-white" : "text-white/55 hover:bg-white/5 hover:text-white"}`}>
              {r.version} <span className="ml-3 text-white/30">{r.items.length}</span>
            </a>
          ))}
        </nav>
      </aside>
      <div className="space-y-16">
        {shown.length === 0 && <p className="text-white/50">No entry mentions “{q}”. Try a feature name such as “export” or “cache”.</p>}
        {shown.map((r) => (
          <section key={r.version} id={`v-${r.version}`} className="scroll-mt-28">
            <div className="flex flex-wrap items-baseline gap-x-4 gap-y-1">
              <h2 className="flex items-center gap-3 text-3xl font-semibold tracking-tight">
                <span className={`size-2.5 rounded-full ${r.version === "Unreleased" ? "bg-white/40" : "bg-volt shadow-[0_0_12px_#ffd60a]"}`} />
                {r.version === "Unreleased" ? "Next release" : r.version}
              </h2>
              <span className="text-sm text-white/45">{r.date ? day(r.date) : r.version === "Unreleased" ? "On main, not yet published" : ""}</span>
            </div>
            <ul className="mt-6 max-w-[72ch] space-y-4 border-l border-white/10 text-white/70 [&_a]:text-volt-soft [&_a]:underline [&_code]:rounded [&_code]:bg-white/[.07] [&_code]:px-1 [&_code]:font-mono [&_code]:text-[0.86em] [&_code]:text-white">
              {r.items.map((i, n) => (
                <li key={n} className="relative pl-6 leading-7 before:absolute before:top-[0.7em] before:-left-[3px] before:size-[5px] before:rounded-full before:bg-white/30" dangerouslySetInnerHTML={{ __html: i }} />
              ))}
            </ul>
          </section>
        ))}
      </div>
    </div>
  );
}
