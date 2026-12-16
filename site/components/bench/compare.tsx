"use client";

import { useState } from "react";

import { GROUPS, type Group, METRICS, RELEASES } from "@/lib/bench";

const fmt = (n: number) => (n >= 100 ? Math.round(n).toLocaleString("en-US") : String(n));

/** Bars for volt.rs and Next.js, by release and by group of metrics. */
export function Compare() {
  const [release, setRelease] = useState(RELEASES[0].version);
  const [group, setGroup] = useState<Group>("throughput");
  const r = RELEASES.find((x) => x.version === release)!;
  const rows = METRICS.filter((m) => m.group === group && r.values[m.id]);
  const pill = (on: boolean) => `shrink-0 whitespace-nowrap rounded-full px-4 py-1.5 text-sm transition ${on ? "bg-white text-black" : "text-white/60 hover:text-white"}`;
  return (
    <div className="rounded-3xl border border-white/10 bg-white/[.03] p-5 sm:p-8">
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div className="flex max-w-full gap-1 overflow-x-auto rounded-full border border-white/10 p-1 [scrollbar-width:none]" role="tablist" aria-label="Metric group">
          {GROUPS.map((g) => <button key={g.id} type="button" role="tab" aria-selected={group === g.id} className={pill(group === g.id)} onClick={() => setGroup(g.id)}>{g.label}</button>)}
        </div>
        <label className="flex items-center gap-2 text-sm text-white/60">
          Release
          <select value={release} onChange={(e) => setRelease(e.target.value)} className="rounded-full border border-white/15 bg-black px-3 py-1.5 text-white">
            {RELEASES.map((x) => <option key={x.version} value={x.version}>{x.version} · {x.date}</option>)}
          </select>
        </label>
      </div>
      <p className="mt-5 text-sm text-white/45">
        volt.rs {r.version}{r.next ? ` against Next.js ${r.next} on Node.js` : ", no Next.js run for this release"}. {r.note}
      </p>
      <div className="mt-8 min-h-[25rem] space-y-7">
        {rows.length === 0 && <p className="text-white/50">This release has no numbers in this group.</p>}
        {rows.map((m) => {
          const [v, n] = r.values[m.id];
          const max = Math.max(v, n ?? 0);
          const ratio = n ? (m.better === "higher" ? v / n : n / v) : null;
          return (
            <div key={m.id}>
              <div className="flex flex-wrap items-baseline justify-between gap-2">
                <span className="text-white/85">{m.label}</span>
                {ratio && <span className="font-mono text-sm text-volt">{ratio.toFixed(1)}× {m.better === "higher" ? "more" : m.group === "memory" ? "less" : "faster"}</span>}
              </div>
              <div className="mt-2.5 space-y-1.5">
                {([["volt.rs", v, "bg-volt"], ["Next.js", n, "bg-white/30"]] as const).map(([name, val, color]) =>
                  val == null ? null : (
                    <div key={name} className="grid grid-cols-[3.75rem_1fr_5.5rem] items-center gap-2 text-sm sm:grid-cols-[4.5rem_1fr_6.5rem] sm:gap-3">
                      <span className="text-white/50">{name}</span>
                      <span className="h-2.5 rounded-full bg-white/5">
                        <span className={`block h-full rounded-full ${color} transition-[width] duration-700 ease-out`} style={{ width: `${Math.max(1, (val / max) * 100)}%` }} />
                      </span>
                      <span className="text-right tabular-nums text-white/80">{fmt(val)} {m.unit}</span>
                    </div>
                  ),
                )}
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
