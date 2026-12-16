"use client";

import { useState } from "react";

import { CopyCommand } from "@/components/shared";
import SpotlightCard from "@/components/rb/SpotlightCard";
import { createCommand, type Template, templateSource } from "@/lib/templates";

/** One template: a screenshot gallery in a browser frame, what it shows and the command that scaffolds it. */
export function TemplateCard({ t }: { t: Template }) {
  const [i, setI] = useState(0);
  const current = t.shots[i];
  return (
    <SpotlightCard
      className="grid grid-cols-1 gap-0 overflow-hidden rounded-3xl border border-white/10 bg-white/[.03] !p-0 lg:grid-cols-[minmax(0,1.25fr)_minmax(0,1fr)]"
      spotlightColor="rgba(255,214,10,0.12)"
    >
      <div className="border-b border-white/10 bg-white/[.02] p-4 sm:p-6 lg:border-r lg:border-b-0">
        <div className="overflow-hidden rounded-xl border border-white/10 shadow-2xl shadow-black/50">
          <div className="flex items-center gap-1.5 border-b border-white/10 bg-[#16161b] px-3 py-2">
            <i className="size-2.5 rounded-full bg-white/15" />
            <i className="size-2.5 rounded-full bg-white/15" />
            <i className="size-2.5 rounded-full bg-white/15" />
            <span className="ml-3 truncate font-mono text-xs text-white/40">localhost:3000</span>
          </div>
          <img src={current.src} width={current.width} height={current.height} alt={current.alt} loading="lazy" className="block h-auto w-full bg-white" />
        </div>
        {t.shots.length > 1 && (
          <div className="mt-4 flex gap-2" role="tablist" aria-label={`${t.title} screenshots`}>
            {t.shots.map((s, n) => (
              <button
                key={s.src}
                type="button"
                role="tab"
                aria-selected={n === i}
                aria-label={s.alt}
                onClick={() => setI(n)}
                className={`h-12 w-20 overflow-hidden rounded-md border transition ${n === i ? "border-volt" : "border-white/10 opacity-60 hover:opacity-100"}`}
              >
                <img src={s.src} alt="" className="h-full w-full object-cover object-top" />
              </button>
            ))}
          </div>
        )}
      </div>
      <div className="flex flex-col p-6 sm:p-8">
        <div className="flex flex-wrap items-center gap-3">
          <h2 className="text-2xl font-semibold tracking-tight">{t.title}</h2>
          <code className="rounded-full border border-white/15 px-2.5 py-0.5 font-mono text-xs text-volt">{t.name}</code>
        </div>
        <p className="mt-3 text-white/60">{t.summary}</p>
        <ul className="mt-6 space-y-2 text-sm text-white/75">
          {t.features.map((f) => (
            <li key={f} className="flex gap-3">
              <span className="mt-2 size-1.5 shrink-0 rounded-full bg-volt" />
              {f}
            </li>
          ))}
        </ul>
        <p className="mt-6 text-sm text-white/45">
          Needs {t.needs}.{t.extends && ` Built on ${t.extends}, with the same styles and components.`}
        </p>
        <div className="mt-auto pt-8">
          <CopyCommand cmd={createCommand(t.name)} className="flex w-full items-center justify-between gap-4 overflow-x-auto rounded-xl border border-white/15 bg-black/40 px-4 py-3 text-left font-mono hover:bg-black/60" />
          <a href={templateSource(t.name)} className="mt-3 inline-block text-sm text-white/55 hover:text-white">
            Browse the source on GitHub
          </a>
        </div>
      </div>
    </SpotlightCard>
  );
}
