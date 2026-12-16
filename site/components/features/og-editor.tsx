"use client";

import { useState } from "react";

import { OgCard } from "@/components/demo/og-card";
import { Panel } from "./frame";

const THEMES = [
  { name: "Ember", accent: "#facc15", from: "#0a0a0a", to: "#422006" },
  { name: "Ocean", accent: "#67e8f9", from: "#020617", to: "#0c4a6e" },
  { name: "Grape", accent: "#d8b4fe", from: "#0a0a0a", to: "#4c1d95" },
  { name: "Moss", accent: "#bef264", from: "#0a0a0a", to: "#14532d" },
];

/** Type a title and see the share card and the head tags a post gets. */
export function OgEditor() {
  const [title, setTitle] = useState("Share images without a design tool");
  const [eyebrow, setEyebrow] = useState("seo · og");
  const [theme, setTheme] = useState(THEMES[0]);
  const esc = (s: string) => s.replace(/"/g, "&quot;");
  return (
    <div className="grid grid-cols-1 gap-4 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.25fr)]">
      <div className="space-y-4">
        <label className="block text-sm"><span className="text-white/60">Title</span><input value={title} onChange={(e) => setTitle(e.target.value)} maxLength={80} className="mt-1.5 h-10 w-full rounded-xl border border-white/15 bg-black/40 px-3 outline-none focus:border-volt focus-visible:outline-none" /></label>
        <label className="block text-sm"><span className="text-white/60">Tags</span><input value={eyebrow} onChange={(e) => setEyebrow(e.target.value)} maxLength={40} className="mt-1.5 h-10 w-full rounded-xl border border-white/15 bg-black/40 px-3 outline-none focus:border-volt focus-visible:outline-none" /></label>
        <div className="text-sm">
          <span className="text-white/60">Colours</span>
          <div className="mt-1.5 flex flex-wrap gap-2">
            {THEMES.map((t) => (
              <button key={t.name} type="button" aria-pressed={t === theme} onClick={() => setTheme(t)} className={`flex items-center gap-2 rounded-full border px-3 py-1.5 ${t === theme ? "border-white" : "border-white/15"}`}>
                <span className="size-3 rounded-full" style={{ background: `linear-gradient(135deg, ${t.from}, ${t.to})`, boxShadow: `inset 0 0 0 2px ${t.accent}` }} />{t.name}
              </button>
            ))}
          </div>
        </div>
        <Panel title="app/blog/[slug]/opengraph-image.tsx">
          <pre className="overflow-x-auto p-4 font-mono text-[12.5px] leading-relaxed text-white/80">{`export const size = { width: 1200, height: 630 };

export default function Image({ params }) {
  return new ImageResponse(
    <ShareCard
      eyebrow="${eyebrow}"
      title="${title}"
      accent="${theme.accent}"
    />,
    size,
  );
}`}</pre>
        </Panel>
      </div>
      <div className="space-y-4">
        <div className="rounded-2xl border border-white/10 bg-white/[.03] p-4">
          <OgCard eyebrow={eyebrow} title={title} footer="December 8, 2026" accent={theme.accent} from={theme.from} to={theme.to} />
          <div className="mt-3 rounded-lg bg-white p-3 text-black">
            <p className="text-xs text-zinc-500">example.com</p>
            <p className="truncate text-sm font-semibold">{title || "Untitled"}</p>
            <p className="truncate text-xs text-zinc-500">How the link looks in a chat, under the card.</p>
          </div>
        </div>
        <Panel title="rendered <head>">
          <pre className="overflow-x-auto p-4 font-mono text-[12px] leading-relaxed text-emerald-200/90">{`<title>${esc(title)} · blog</title>
<meta property="og:title" content="${esc(title)}" />
<meta property="og:image" content="/blog/share-images/opengraph-image?a1b2c3" />
<meta property="og:image:width" content="1200" />
<meta property="og:image:height" content="630" />
<meta name="twitter:card" content="summary_large_image" />`}</pre>
        </Panel>
      </div>
    </div>
  );
}
