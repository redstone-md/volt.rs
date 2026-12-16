import type { ReactNode } from "react";
import Link from "volt-rs/link";

import { SiteFooter } from "@/components/site/footer";
import { SiteHeader } from "@/components/site/header";
import { CopyCommand } from "@/components/shared";
import { type Extracted, TemplateDetails } from "@/components/templates/details";
import content from "@/content/templates.json";
import { createCommand, TEMPLATES, templateSource } from "@/lib/templates";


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
            <h1 className="mt-4 text-5xl font-semibold tracking-tight sm:text-7xl">{t.title}</h1>
            <p className="mt-5 max-w-3xl text-lg text-white/60 sm:text-xl">{t.summary}</p>
            <div className="mt-8 flex flex-col gap-4 sm:flex-row sm:flex-wrap sm:items-center">
              <CopyCommand cmd={createCommand(name)} className="flex max-w-full items-center gap-4 rounded-xl border border-volt/30 bg-volt/[.06] px-4 py-3 text-left font-mono hover:bg-volt/10 max-sm:[&_code]:whitespace-normal max-sm:[&_code]:[overflow-wrap:anywhere]" />
              <p className="text-sm text-white/45">
                Needs {t.needs}.{extra?.extends && <> Built on <Link className="text-white/70 underline underline-offset-4" href={`/templates/${extra.extends}`}>{extra.extends}</Link>.</>}{" "}
                <a className="text-white/70 underline underline-offset-4" href={templateSource(name)}>Source on GitHub</a>
              </p>
            </div>
          </div>
        </section>

        <section className="mx-auto max-w-6xl px-5 pt-12" aria-label="Live demo">
          {children}
          <p className="mt-3 text-sm text-white/40">The pages run in your browser on sample data. The real template runs the Rust code named in the log on the server.</p>
        </section>

        {extra && <TemplateDetails extra={extra} />}

        <nav className="mx-auto mt-8 grid max-w-6xl gap-4 px-5 pb-24 sm:grid-cols-2" aria-label="Other templates">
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
