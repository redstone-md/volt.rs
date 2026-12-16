"use client";

import { createContext, type ReactNode, useCallback, useContext, useEffect, useMemo, useRef, useState } from "react";

/** What the real app's server would have done for the last click: shown under the demo. */
export type ServerEvent = { kind: "loader" | "action" | "api" | "guard" | "cache" | "middleware" | "mail" | "webhook"; name: string; detail?: string; file?: string };
type LoggedEvent = ServerEvent & { id: number; at: number };

type Demo = {
  path: string;
  go: (path: string) => void;
  log: (...events: ServerEvent[]) => void;
};

const DemoContext = createContext<Demo | null>(null);

export function useDemo(): Demo {
  const ctx = useContext(DemoContext);
  if (!ctx) throw new Error("useDemo outside a DemoFrame");
  return ctx;
}

/** Splits `/orders?status=paid` into the path and its query parameters. */
export function parsePath(full: string) {
  const [path, query = ""] = full.split("?");
  return { path, query: new URLSearchParams(query) };
}

/** A link inside a demo: moves the fake browser instead of the real one. */
export function DLink({ to, className, children, onClick }: { to: string; className?: string; children: ReactNode; onClick?: () => void }) {
  const { go } = useDemo();
  return (
    <a
      href={to}
      className={className}
      onClick={(e) => {
        e.preventDefault();
        onClick?.();
        go(to);
      }}
    >
      {children}
    </a>
  );
}

const KIND_COLOR: Record<ServerEvent["kind"], string> = {
  loader: "text-sky-300",
  action: "text-volt",
  api: "text-emerald-300",
  guard: "text-orange-300",
  cache: "text-violet-300",
  middleware: "text-pink-300",
  mail: "text-teal-300",
  webhook: "text-lime-300",
};

/**
 * A fake browser window running one template's pages in memory. `render` maps the current path to a page;
 * pages call `go` to navigate and `log` to show which loader or action the real server would run.
 */
export function DemoFrame({
  app,
  start,
  render,
  onNavigate,
  dark = false,
  height = "h-[min(640px,72svh)]",
}: {
  app: string;
  start: string;
  render: (path: string) => ReactNode;
  onNavigate?: (path: string) => ServerEvent[];
  dark?: boolean;
  height?: string;
}) {
  const [stack, setStack] = useState({ items: [start], at: 0 });
  const [events, setEvents] = useState<LoggedEvent[]>([]);
  const [key, setKey] = useState(0);
  const seq = useRef(0);
  const scroller = useRef<HTMLDivElement>(null);
  const path = stack.items[stack.at];

  const log = useCallback((...list: ServerEvent[]) => {
    setEvents((prev) => [...list.map((e) => ({ ...e, id: ++seq.current, at: Date.now() })).reverse(), ...prev].slice(0, 30));
  }, []);

  // Navigation events are logged after the render that shows the new page, so they see the state
  // that the click which started the navigation has just set (a sign-in, for example).
  const [tick, setTick] = useState(0);
  const onNavigateRef = useRef(onNavigate);
  onNavigateRef.current = onNavigate;
  useEffect(() => {
    const extra = onNavigateRef.current?.(path);
    if (extra?.length) log(...extra);
    scroller.current?.scrollTo({ top: 0 });
  }, [tick]);
  const visit = useCallback((_to: string) => setTick((t) => t + 1), []);

  const go = useCallback(
    (to: string) => {
      setStack((s) => ({ items: [...s.items.slice(0, s.at + 1), to], at: s.at + 1 }));
      visit(to);
    },
    [visit],
  );

  const move = (d: number) => {
    const at = stack.at + d;
    if (at < 0 || at >= stack.items.length) return;
    setStack({ ...stack, at });
    visit(stack.items[at]);
  };

  const value = useMemo(() => ({ path, go, log }), [path, go, log]);
  const btn = "grid size-7 place-items-center rounded-md text-white/60 hover:bg-white/10 hover:text-white disabled:opacity-30 disabled:hover:bg-transparent";

  return (
    <DemoContext.Provider value={value}>
      <div className="overflow-hidden rounded-2xl border border-white/15 bg-[#16161b] shadow-2xl shadow-black/60">
        <div className="flex items-center gap-1.5 border-b border-white/10 px-3 py-2">
          <span className="mr-2 hidden gap-1.5 sm:flex" aria-hidden>
            <i className="size-2.5 rounded-full bg-white/15" />
            <i className="size-2.5 rounded-full bg-white/15" />
            <i className="size-2.5 rounded-full bg-white/15" />
          </span>
          <button type="button" className={btn} onClick={() => move(-1)} disabled={stack.at === 0} aria-label="Back">‹</button>
          <button type="button" className={btn} onClick={() => move(1)} disabled={stack.at === stack.items.length - 1} aria-label="Forward">›</button>
          <button type="button" className={btn} onClick={() => { setKey(key + 1); visit(path); }} aria-label="Reload">↻</button>
          <div className="ml-1 min-w-0 flex-1 truncate rounded-md bg-black/40 px-3 py-1 font-mono text-xs text-white/55">
            <span className="text-white/30">localhost:3000</span>
            {path}
          </div>
          <span className="hidden font-mono text-[11px] text-white/35 sm:block">{app}</span>
        </div>
        <div ref={scroller} className={`@container relative overflow-y-auto ${height} ${dark ? "bg-[#09090b] text-zinc-100 [color-scheme:dark]" : "bg-white text-zinc-950 [color-scheme:light]"}`}>
          <div key={`${key}:${path}`} className="min-h-full">{render(path)}</div>
        </div>
        <ServerLog events={events} />
      </div>
    </DemoContext.Provider>
  );
}

function ServerLog({ events }: { events: LoggedEvent[] }) {
  return (
    <div className="border-t border-white/10 bg-[#0c0c10] px-4 py-3 font-mono text-xs" aria-live="polite">
      <div className="mb-2 flex items-center justify-between text-white/40">
        <span>What the Rust server would run</span>
        <span>{events.length ? `${events.length} event${events.length > 1 ? "s" : ""}` : "click around"}</span>
      </div>
      <ol className="max-h-24 min-h-12 space-y-1 overflow-y-auto">
        {events.length === 0 && <li className="text-white/30">Every navigation and form in the window above shows up here.</li>}
        {events.map((e, i) => (
          <li key={e.id} className={`flex gap-3 ${i === 0 ? "animate-[fadein_.4s_ease]" : ""}`}>
            <span className={`w-20 shrink-0 ${KIND_COLOR[e.kind]}`}>{e.kind}</span>
            <span className="shrink-0 text-white/85">{e.name}</span>
            {e.detail && <span className="truncate text-white/45">{e.detail}</span>}
            {e.file && <span className="ml-auto hidden shrink-0 text-white/25 md:block">{e.file}</span>}
          </li>
        ))}
      </ol>
    </div>
  );
}
