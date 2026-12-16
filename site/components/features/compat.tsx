"use client";

import { useState } from "react";

import rows from "@/content/compat.json";

const STATUS = {
  same: ["Works as is", "bg-emerald-400/15 text-emerald-300"],
  changed: ["Moves to Rust", "bg-volt/15 text-volt"],
  missing: ["Not yet", "bg-white/10 text-white/60"],
} as const;
type Status = keyof typeof STATUS;

/** Searchable table of Next.js features and what they become in volt, from docs/migrating-from-nextjs.md. */
export function Compat() {
  const [q, setQ] = useState("");
  const [only, setOnly] = useState<Status | null>(null);
  const matching = (rows as { status: Status; next: string; volt: string }[]).filter(
    (r) => !q || `${r.next} ${r.volt}`.replace(/<[^>]+>/g, "").toLowerCase().includes(q.toLowerCase()),
  );
  const list = matching.filter((r) => !only || r.status === only);
  return (
    <div className="rounded-3xl border border-white/10 bg-white/[.03] p-5 sm:p-8">
      <div className="flex flex-wrap items-center gap-3">
        <input value={q} onChange={(e) => setQ(e.target.value)} placeholder="Search: revalidatePath, cookies, sitemap…" aria-label="Search Next.js features" className="h-10 min-w-56 flex-1 rounded-full border border-white/15 bg-black/40 px-4 text-sm outline-none focus:border-volt focus-visible:outline-none" />
        <div className="flex flex-wrap gap-1">
          {(Object.keys(STATUS) as Status[]).map((s) => (
            <button key={s} type="button" aria-pressed={only === s} onClick={() => setOnly(only === s ? null : s)} className={`rounded-full border px-3 py-1.5 text-sm ${only === s ? `border-transparent ${STATUS[s][1]}` : "border-white/15 text-white/60 hover:border-white/30 hover:text-white"}`}>
              {STATUS[s][0]} <span className="opacity-60">{matching.filter((r) => r.status === s).length}</span>
            </button>
          ))}
        </div>
      </div>
      <div className="mt-6 hidden grid-cols-[7.5rem_1fr_1fr] gap-5 border-b border-white/10 pb-2 text-xs text-white/45 md:grid"><span>Status</span><span>In Next.js</span><span>In volt.rs</span></div>
      <div className="divide-y divide-white/[.07] text-sm [&_a]:text-volt-soft [&_a]:underline [&_code]:font-mono [&_code]:text-[12.5px] [&_code]:text-white">
        {list.map((r, i) => (
          <div key={i} className="grid gap-2 py-3.5 md:grid-cols-[7.5rem_1fr_1fr] md:gap-5">
            <span><span className={`rounded-full px-2 py-0.5 text-xs ${STATUS[r.status][1]}`}>{STATUS[r.status][0]}</span></span>
            <span className="text-white/80" dangerouslySetInnerHTML={{ __html: r.next }} />
            <span className="text-white/55" dangerouslySetInnerHTML={{ __html: r.volt || (r.status === "missing" ? "Not available yet." : "") }} />
          </div>
        ))}
        {list.length === 0 && <p className="py-6 text-white/50">Nothing matches. Try another word, or clear the filter.</p>}
      </div>
    </div>
  );
}
