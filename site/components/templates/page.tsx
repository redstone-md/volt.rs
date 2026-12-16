import type { ReactNode } from "react";
import Link from "volt-rs/link";

import { SiteFooter } from "@/components/site/footer";
import { SiteHeader } from "@/components/site/header";
import { CopyCommand } from "@/components/shared";
import content from "@/content/templates.json";
import { createCommand, TEMPLATES, templateSource } from "@/lib/templates";

type Extracted = { extends: string | null; options: Record<string, { choices: string[]; default: string }>; features: { feature: string; where: string }[]; env: { name: string; purpose: string }[] };

/** One template: what it is, a working demo of its pages, and where each feature lives in the scaffolded project. */
export function TemplatePage({ name, children }: { name: string; children: ReactNode }) {
  const t = TEMPLATES.find((x) => x.name === name)!;
  const extra = (content as Record<string, Extracted>)[name];
  const i = TEMPLATES.indexOf(t);
  const prev = TEMPLATES[(i + TEMPLATES.length - 1) % TEMPLATES.length];
  const next = TEMPLATES[(i + 1) % TEMPLATES.length];
  return (
    <>
      <SiteHeader current="templates" />
      <main>
        <section className="relative isolate overflow-hidden">
          <div aria-hidden className="absolute -top-40 left-1/2 -z-10 h-[520px] w-[900px] -translate-x-1/2 rounded-full bg-[radial-gradient(closest-side,rgba(255,214,10,0.12),transparent)]" />
          <div className="mx-auto max-w-6xl px-5 pt-32 sm:pt-40">
            <Link href="/templates" className="text-sm text-white/50 hover:text-white">← All templates</Link>
            <div className="mt-4 grid grid-cols-1 gap-8 lg:grid-cols-[minmax(0,1fr)_380px] lg:items-end">
              <div>
                <h1 className="text-5xl font-semibold tracking-tight sm:text-6xl">{t.title}</h1>
                <p className="mt-5 max-w-2xl text-lg text-white/60">{t.summary}</p>
              </div>
              <div className="space-y-3">
                <CopyCommand cmd={createCommand(name)} className="flex w-full items-center justify-between gap-4 overflow-x-auto rounded-xl border border-white/15 bg-white/5 px-4 py-3 text-left font-mono hover:bg-white/10" />
                <p className="text-sm text-white/45">
                  Needs {t.needs}.{extra?.extends && <> Built on <Link className="text-white/70 underline underline-offset-4" href={`/templates/${extra.extends}`}>{extra.extends}</Link>.</>}{" "}
                  <a className="text-white/70 underline underline-offset-4" href={templateSource(name)}>Source</a>
                </p>
              </div>
            </div>
          </div>
        </section>

        <section className="mx-auto max-w-6xl px-5 pt-12" aria-label="Live demo">
          {children}
          <p className="mt-3 text-sm text-white/40">The pages run in your browser on sample data. The real template runs the Rust code named in the log on the server.</p>
        </section>

        {(extra?.features.length ?? 0) > 0 && (
          <section className="mx-auto max-w-6xl px-5 pt-20">
            <h2 className="text-3xl font-semibold tracking-tight sm:text-4xl">Where everything lives</h2>
            <p className="mt-3 max-w-2xl text-white/55">From the README that comes with the project.</p>
            <div className="mt-8 overflow-x-auto rounded-2xl border border-white/10">
              <table className="w-full text-sm">
                <thead className="bg-white/[.04] text-left"><tr><th className="px-5 py-3 font-medium">Feature</th><th className="px-5 py-3 font-medium">Files</th></tr></thead>
                <tbody className="divide-y divide-white/[.07] align-top [&_code]:font-mono [&_code]:text-[12.5px] [&_code]:text-volt-soft">
                  {extra!.features.map((f) => (
                    <tr key={f.feature}>
                      <td className="px-5 py-3 text-white/80" dangerouslySetInnerHTML={{ __html: f.feature }} />
                      <td className="px-5 py-3 text-white/55" dangerouslySetInnerHTML={{ __html: f.where }} />
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </section>
        )}

        {Object.keys(extra?.options ?? {}).length > 0 && (
          <section className="mx-auto max-w-6xl px-5 pt-16">
            <h2 className="text-2xl font-semibold tracking-tight">Options at creation</h2>
            <div className="mt-5 flex flex-wrap gap-3 font-mono text-sm">
              {Object.entries(extra!.options).map(([k, o]) => (
                <div key={k} className="rounded-xl border border-white/10 bg-white/[.03] px-4 py-3">
                  <span className="text-white/45">--{k} </span>
                  {o.choices.map((c, n) => <span key={c} className={c === o.default ? "text-volt" : "text-white/75"}>{n ? " | " : ""}{c}</span>)}
                </div>
              ))}
            </div>
          </section>
        )}

        <nav className="mx-auto mt-20 grid max-w-6xl gap-4 px-5 pb-24 sm:grid-cols-2" aria-label="Other templates">
          <Link href={`/templates/${prev.name}`} className="rounded-2xl border border-white/10 p-5 hover:border-white/30">
            <span className="text-sm text-white/45">Previous</span>
            <span className="mt-1 block font-medium">{prev.title}</span>
          </Link>
          <Link href={`/templates/${next.name}`} className="rounded-2xl border border-white/10 p-5 text-right hover:border-white/30">
            <span className="text-sm text-white/45">Next</span>
            <span className="mt-1 block font-medium">{next.title}</span>
          </Link>
        </nav>
      </main>
      <SiteFooter />
    </>
  );
}
