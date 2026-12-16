"use client";

import { useState } from "react";

import { CopyButton } from "@/components/shared";
import { Panel } from "./frame";

const TREE: { path: string; depth: number; size?: string; about: string }[] = [
  { path: "target/release/my-app", depth: 0, size: "12 MB", about: "The whole server: HTTP, routing, your Rust loaders and actions, and QuickJS to render React. Statically linked Rust, no runtime to install." },
  { path: ".volt/", depth: 0, size: "3.5 MB", about: "Everything the binary reads at start. Copy it next to the binary." },
  { path: "manifest.json", depth: 1, about: "Routes, chunks and the build id." },
  { path: "server/server-*.js", depth: 1, about: "The React render bundle evaluated by each QuickJS worker, with its bytecode cache (.qbc) so workers start in about a millisecond." },
  { path: "static/", depth: 1, about: "Hashed JS, CSS and media, with .br and .gz next to each file, served with immutable caching." },
  { path: "prerender/", depth: 1, about: "Pages rendered at build time and their route data, loaded into memory at start." },
  { path: "metadata/", depth: 1, about: "Icons, Open Graph images and other metadata files from app/." },
  { path: "public/", depth: 0, about: "Your static files, served from the site root with ETags." },
];

const TARGETS = {
  Docker: `FROM rust:1-bookworm AS build
RUN curl -fsSL https://deb.nodesource.com/setup_22.x | bash - \\
 && apt-get install -y nodejs
WORKDIR /app
COPY . .
RUN npm ci && npx volt build

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=build /app/target/release/my-app /app/server
COPY --from=build /app/.volt /app/.volt
COPY --from=build /app/public /app/public
COPY --from=build /app/volt.toml /app/volt.toml
ENV PORT=3000 VOLT_ROOT=/app
CMD ["/app/server"]`,
  systemd: `[Service]
WorkingDirectory=/srv/my-app
Environment=PORT=3000
ExecStart=/srv/my-app/server
Restart=always`,
  "Static host": `# apps without Rust loaders, actions or middleware
npx volt export        # writes out/
# upload out/ to GitHub Pages, S3, Netlify or nginx;
# this site is built exactly this way`,
} as const;

/** Click through what volt build writes, then pick where it goes. */
export function DeployExplorer() {
  const [sel, setSel] = useState(0);
  const [target, setTarget] = useState<keyof typeof TARGETS>("Docker");
  return (
    <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
      <Panel title="after volt build">
        <ul className="p-2 font-mono text-[13px]">
          {TREE.map((t, i) => (
            <li key={t.path}>
              <button type="button" onClick={() => setSel(i)} aria-pressed={sel === i} className={`flex w-full items-center justify-between rounded-lg px-3 py-2 text-left ${sel === i ? "bg-volt/10 text-white" : "text-white/65 hover:bg-white/5"}`} style={{ paddingLeft: `${0.75 + t.depth * 1.25}rem` }}>
                <span>{t.depth ? "└ " : ""}{t.path}</span>
                {t.size && <span className="text-volt">{t.size}</span>}
              </button>
            </li>
          ))}
        </ul>
        <p className="min-h-20 border-t border-white/10 px-5 py-4 text-sm text-white/70">{TREE[sel].about}</p>
      </Panel>
      <Panel
        title="deploy to"
        right={<CopyButton text={TARGETS[target]} className="text-white/60 hover:text-white" />}
      >
        <div className="flex gap-1 border-b border-white/10 p-2" role="tablist">
          {(Object.keys(TARGETS) as (keyof typeof TARGETS)[]).map((k) => (
            <button key={k} type="button" role="tab" aria-selected={k === target} onClick={() => setTarget(k)} className={`rounded-lg px-3 py-1.5 text-sm ${k === target ? "bg-white/10 text-white" : "text-white/55 hover:text-white"}`}>{k}</button>
          ))}
        </div>
        <pre className="overflow-x-auto p-4 font-mono text-[12.5px] leading-relaxed text-white/80">{TARGETS[target]}</pre>
      </Panel>
    </div>
  );
}
