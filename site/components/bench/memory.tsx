"use client";

import { useEffect, useRef, useState } from "react";

import { TRACE } from "@/lib/data";

const PHASES: [number, number, string][] = [[0, 5, "Idle"], [5, 20, "/ at 64 connections"], [20, 30, "/about at 64"], [30, 45, "/ at 256"], [45, 80, "After the load"]];
const W = 800, H = 280, MAX = 360;
const x = (t: number) => (t / 80) * W;
const y = (mb: number) => H - (mb / MAX) * H;
const line = (k: "volt" | "next", upTo: number) => TRACE.filter((p) => p.t <= upTo).map((p, i) => `${i ? "L" : "M"}${x(p.t)} ${y(p[k])}`).join("");

/** The 80 second memory trace, played back in 8 seconds or scrubbed by hand. */
export function MemoryPlayer() {
  const [t, setT] = useState(80);
  const [playing, setPlaying] = useState(false);
  const raf = useRef(0);
  useEffect(() => {
    if (!playing) return;
    let last = performance.now();
    const step = (now: number) => {
      const dt = Math.max(0, now - last);
      last = now;
      setT((v) => {
        const n = Math.min(80, v + dt / 100);
        if (n >= 80) setPlaying(false);
        return n;
      });
      raf.current = requestAnimationFrame(step);
    };
    raf.current = requestAnimationFrame(step);
    return () => cancelAnimationFrame(raf.current);
  }, [playing]);
  const at = TRACE[Math.min(80, Math.floor(t))];
  const phase = PHASES.find(([a, b]) => t >= a && t < b) ?? PHASES[4];
  return (
    <div className="rounded-3xl border border-white/10 bg-white/[.03] p-5 sm:p-8">
      <div className="flex flex-wrap items-center gap-3">
        <button
          type="button"
          onClick={() => { if (t >= 80) setT(0); setPlaying(!playing); }}
          className="rounded-full bg-volt px-5 py-2 text-sm font-medium text-black"
        >
          {playing ? "Pause" : t >= 80 ? "Replay the run" : "Play"}
        </button>
        <input type="range" min={0} max={80} step={0.5} value={t} onChange={(e) => { setPlaying(false); setT(Number(e.target.value)); }} className="min-w-40 flex-1 accent-[#ffd60a]" aria-label="Second of the run" />
        <span className="w-14 text-right font-mono text-sm text-white/60">{Math.floor(t)} s</span>
      </div>
      <div className="mt-6 grid gap-3 sm:grid-cols-3">
        <div className="rounded-2xl border border-white/10 p-4"><p className="text-sm text-white/50">Phase</p><p className="mt-1 font-medium">{phase[2]}</p></div>
        <div className="rounded-2xl border border-volt/30 bg-volt/5 p-4"><p className="text-sm text-white/50">volt.rs</p><p className="mt-1 text-2xl font-semibold tabular-nums text-volt">{at.volt} MB</p></div>
        <div className="rounded-2xl border border-white/10 p-4"><p className="text-sm text-white/50">Next.js</p><p className="mt-1 text-2xl font-semibold tabular-nums">{at.next} MB</p></div>
      </div>
      <svg viewBox={`0 0 ${W} ${H + 30}`} className="mt-6 w-full" role="img" aria-label={`Memory at second ${Math.floor(t)}: volt.rs ${at.volt} MB, Next.js ${at.next} MB`}>
        {PHASES.map(([a, b, label], i) => (
          <g key={label}>
            <rect x={x(a)} y={0} width={x(b) - x(a)} height={H} fill={i % 2 ? "rgba(255,255,255,.025)" : "transparent"} />
            <text x={x(a) + 6} y={H + 20} fontSize={12} fill="rgba(255,255,255,.4)" className="hidden sm:block">{label}</text>
          </g>
        ))}
        {[0, 100, 200, 300].map((v) => (
          <g key={v}><line x1={0} x2={W} y1={y(v)} y2={y(v)} stroke="rgba(255,255,255,.07)" /><text x={4} y={y(v) - 4} fontSize={11} fill="rgba(255,255,255,.35)">{v} MB</text></g>
        ))}
        <line x1={0} x2={W} y1={y(70)} y2={y(70)} stroke="rgba(255,255,255,.45)" strokeDasharray="5 5" />
        <text x={W - 6} y={y(70) - 6} fontSize={11} textAnchor="end" fill="rgba(255,255,255,.6)">70 MB budget</text>
        <path d={line("next", 80)} fill="none" stroke="rgba(255,255,255,.12)" strokeWidth={2} />
        <path d={line("volt", 80)} fill="none" stroke="rgba(255,214,10,.18)" strokeWidth={2} />
        <path d={line("next", t)} fill="none" stroke="rgba(255,255,255,.6)" strokeWidth={2.5} />
        <path d={line("volt", t)} fill="none" stroke="#ffd60a" strokeWidth={3} />
        <line x1={x(t)} x2={x(t)} y1={0} y2={H} stroke="rgba(255,255,255,.5)" />
        <circle cx={x(t)} cy={y(at.next)} r={5} fill="#fff" />
        <circle cx={x(t)} cy={y(at.volt)} r={5} fill="#ffd60a" />
      </svg>
    </div>
  );
}
