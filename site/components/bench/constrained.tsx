"use client";

import { useState } from "react";

import { CONSTRAINED } from "@/lib/bench";

/** Pick a cgroup limit and see what the same binary did inside it. */
export function Constrained() {
  const [i, setI] = useState(0);
  const c = CONSTRAINED[i];
  return (
    <div className="grid gap-6 rounded-3xl border border-white/10 bg-white/[.03] p-5 sm:p-8 lg:grid-cols-[1fr_1.2fr]">
      <div>
        <p className="text-sm text-white/50">Memory limit</p>
        <div className="mt-3 grid grid-cols-3 gap-2" role="radiogroup" aria-label="Memory limit">
          {CONSTRAINED.map((x, n) => (
            <button key={x.memory} type="button" role="radio" aria-checked={n === i} onClick={() => setI(n)} className={`whitespace-nowrap rounded-xl border px-3 py-3 text-left transition sm:px-4 ${n === i ? "border-volt bg-volt/10" : "border-white/10 hover:border-white/30"}`}>
              <span className="block text-lg font-semibold tabular-nums sm:text-xl">{x.memory} MB</span>
              <span className="block text-xs text-white/50">{x.cpu}</span>
            </button>
          ))}
        </div>
        <div className="mt-8">
          <div className="flex justify-between text-sm"><span className="text-white/50">Peak memory used</span><span className="tabular-nums">{c.peak} of {c.memory} MB</span></div>
          <div className="mt-2 h-4 overflow-hidden rounded-full bg-white/5">
            <div className="h-full rounded-full bg-volt transition-[width] duration-500" style={{ width: `${(c.peak / c.memory) * 100}%` }} />
          </div>
          <p className="mt-3 text-sm text-white/45">No request failed and the limit was never hit. The pool follows the CPU quota and stays at one worker.</p>
        </div>
      </div>
      <dl className="grid grid-cols-2 gap-3">
        {[["Server-rendered", `${c.dyn} req/s`], ["p99 latency", `${c.p99} ms`], ["Static page", `${c.stat.toLocaleString("en-US")} req/s`], ["Start", `${c.start} ms`]].map(([k, v]) => (
          <div key={k} className="rounded-2xl border border-white/10 p-4">
            <dt className="text-sm text-white/50">{k}</dt>
            <dd className="mt-1 text-2xl font-semibold tabular-nums">{v}</dd>
          </div>
        ))}
        <p className="col-span-2 text-sm text-white/45">{c.conns} connections. For scale: Next.js idles at 84 MB before serving a request.</p>
      </dl>
    </div>
  );
}
