"use client";

import { useState } from "react";

import { Panel } from "./frame";

type Mode = "static" | "isr" | "dynamic" | "stream";
type Hit = { at: number; kind: "hit" | "stale" | "render" | "stream"; ms: number; version: number; note: string };

const MODES: { id: Mode; label: string; code: string }[] = [
  { id: "static", label: "Prerendered", code: "// no loader, no revalidate\nexport default function Page() { … }" },
  { id: "isr", label: "revalidate = 10", code: "export const revalidate = 10;\nexport default function Page({ data }) { … }" },
  { id: "dynamic", label: "Dynamic", code: 'export const dynamic = "force-dynamic";\nexport default function Page({ data }) { … }' },
  { id: "stream", label: "Streaming", code: "// app/feed/loading.tsx shows first\nexport default function Loading() { … }" },
];

const KIND = {
  hit: ["from memory", "text-emerald-300"],
  stale: ["stale, refreshing", "text-volt"],
  render: ["rendered", "text-sky-300"],
  stream: ["streamed", "text-violet-300"],
} as const;

/** Send requests to a page in each rendering mode and watch what the server answers with. */
export function CacheSim() {
  const [mode, setMode] = useState<Mode>("isr");
  const [now, setNow] = useState(0);
  const [data, setData] = useState(1);
  const [cache, setCache] = useState<{ version: number; at: number } | null>({ version: 1, at: 0 });
  const [hits, setHits] = useState<Hit[]>([]);

  const pick = (m: Mode) => { setMode(m); setNow(0); setData(1); setHits([]); setCache(m === "dynamic" || m === "stream" ? null : { version: 1, at: 0 }); };
  const request = () => {
    let h: Hit;
    if (mode === "dynamic") h = { at: now, kind: "render", ms: 53, version: data, note: "loader and React render on every request" };
    else if (mode === "stream") h = { at: now, kind: "stream", ms: 53, version: data, note: "shell with loading.tsx at 5 ms, the page when it is ready" };
    else if (!cache) { h = { at: now, kind: "render", ms: 53, version: data, note: "not cached: rendered and kept in memory" }; setCache({ version: data, at: now }); }
    else if (mode === "isr" && now - cache.at >= 10) { h = { at: now, kind: "stale", ms: 1.8, version: cache.version, note: `older than 10 s: old copy sent, one background render stores v${data}` }; setCache({ version: data, at: now }); }
    else h = { at: now, kind: "hit", ms: 1.8, version: cache.version, note: mode === "static" ? "prerendered at build, precomputed headers" : `${Math.round(now - cache.at)} s old, still fresh` };
    setHits([h, ...hits].slice(0, 8));
  };
  const age = cache ? now - cache.at : null;
  const btn = "rounded-full border border-white/15 px-4 py-2 text-sm hover:border-white/40 disabled:opacity-40";

  return (
    <div className="space-y-4">
      <div className="flex max-w-full gap-1 overflow-x-auto rounded-full border border-white/10 p-1 [scrollbar-width:none]" role="tablist" aria-label="Rendering mode">
        {MODES.map((m) => <button key={m.id} type="button" role="tab" aria-selected={mode === m.id} onClick={() => pick(m.id)} className={`shrink-0 whitespace-nowrap rounded-full px-4 py-1.5 text-sm ${mode === m.id ? "bg-white text-black" : "text-white/60 hover:text-white"}`}>{m.label}</button>)}
      </div>
      <div className="grid grid-cols-1 gap-4 lg:grid-cols-[1fr_1.3fr]">
        <div className="space-y-4">
          <Panel title="app/page.tsx"><pre className="overflow-x-auto p-4 font-mono text-[13px] leading-relaxed text-white/80">{MODES.find((m) => m.id === mode)!.code}</pre></Panel>
          <div className="grid grid-cols-3 gap-3 text-sm">
            <div className="rounded-2xl border border-white/10 p-3"><p className="text-white/50">Clock</p><p className="mt-1 text-xl font-semibold tabular-nums">{now} s</p></div>
            <div className="rounded-2xl border border-white/10 p-3"><p className="text-white/50">Data</p><p className="mt-1 text-xl font-semibold">v{data}</p></div>
            <div className="rounded-2xl border border-white/10 p-3"><p className="text-white/50">In memory</p><p className="mt-1 text-xl font-semibold">{cache ? `v${cache.version}` : "none"}</p>{age != null && mode === "isr" && <p className="text-xs text-white/45">{age} s old</p>}</div>
          </div>
          <div className="grid grid-cols-2 gap-2">
            <button type="button" onClick={request} className="rounded-full bg-volt px-4 py-2 text-sm font-medium whitespace-nowrap text-black">Send a request</button>
            <button type="button" onClick={() => setNow(now + 5)} className={btn}>Wait 5 s</button>
            <button type="button" onClick={() => setData(data + 1)} className={btn}>Change the data</button>
            <button type="button" disabled={!cache} onClick={() => { setCache(null); setHits([{ at: now, kind: "render", ms: 0, version: data, note: "ctx.revalidate_path(\"/\") purged the cached page" }, ...hits]); }} className={btn}>revalidate_path</button>
          </div>
        </div>
        <Panel title="responses" right={<span>{hits.length ? "newest first" : ""}</span>}>
          <ol className="min-h-48 divide-y divide-white/[.06] font-mono text-xs">
            {hits.length === 0 && <li className="p-4 text-white/40">Send a request. Then wait, change the data, and send again.</li>}
            {hits.map((h, i) => (
              <li key={hits.length - i} className={`grid grid-cols-[3rem_9rem_1fr] gap-3 p-3 ${i === 0 ? "animate-[fadein_.4s_ease]" : ""}`}>
                <span className="text-white/40">{h.at} s</span>
                <span className={KIND[h.kind][1]}>{h.ms ? `${h.ms} ms ` : ""}{KIND[h.kind][0]}</span>
                <span className="text-white/60">v{h.version} · {h.note}</span>
                {h.kind === "stream" && (
                  <span className="col-span-3 flex h-1.5 overflow-hidden rounded-full bg-white/5"><span className="w-[10%] bg-violet-300" /><span className="w-[90%] bg-violet-300/30" /></span>
                )}
              </li>
            ))}
          </ol>
        </Panel>
      </div>
      <p className="text-sm text-white/45">Timings are the medians from the benchmark: 1.8 ms for a page from memory, 53 ms for a full render under load.</p>
    </div>
  );
}
