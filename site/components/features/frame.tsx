import type { ReactNode } from "react";
import Link from "volt-rs/link";

import { SiteFooter } from "@/components/site/footer";
import { SiteHeader } from "@/components/site/header";
import { FEATURES } from "@/lib/features";

const md = (s: string) => s.split(/`([^`]+)`/).map((part, i) => (i % 2 ? <code key={i} className="font-mono text-[0.9em] text-white">{part}</code> : part));

/** Shared layout of a feature page: title, the interactive part, what it does, and where to read more. */
export function FeaturePage({ slug, children }: { slug: string; children: ReactNode }) {
  const f = FEATURES.find((x) => x.slug === slug)!;
  return (
    <>
      <SiteHeader current="features" />
      <main>
        <section className="relative isolate overflow-hidden">
          <div aria-hidden className="absolute -top-40 left-1/2 -z-10 h-[520px] w-[900px] -translate-x-1/2 rounded-full bg-[radial-gradient(closest-side,rgba(255,214,10,0.12),transparent)]" />
          <div className="mx-auto max-w-6xl px-5 pt-32 sm:pt-40">
            <nav className="-mx-5 flex gap-2 overflow-x-auto px-5 pb-1 text-sm [scrollbar-width:none] sm:mx-0 sm:flex-wrap sm:px-0" aria-label="Features">
              {FEATURES.map((x) => (
                <Link key={x.slug} href={`/features/${x.slug}`} aria-current={x.slug === slug ? "page" : undefined} className={`shrink-0 whitespace-nowrap rounded-full border px-3.5 py-1.5 ${x.slug === slug ? "border-volt/60 bg-volt/10 text-white" : "border-white/10 text-white/55 hover:text-white"}`}>
                  {x.title}
                </Link>
              ))}
            </nav>
            <h1 className="mt-10 max-w-4xl text-5xl leading-[1.02] font-semibold tracking-tight sm:text-7xl">{f.title}</h1>
            <p className="mt-6 max-w-2xl text-lg text-white/60 [&_code]:whitespace-nowrap">{md(f.lead)}</p>
          </div>
        </section>
        <section className="mx-auto max-w-6xl px-5 pt-14">{children}</section>
        <section className="mx-auto grid max-w-6xl grid-cols-1 gap-10 px-5 py-20 lg:grid-cols-[1.4fr_1fr]">
          <ul className="min-w-0 space-y-4">
            {f.points.map((p) => (
              <li key={p} className="flex gap-4 text-white/75"><span className="mt-2.5 size-1.5 shrink-0 rounded-full bg-volt" /><span className="min-w-0 break-words">{md(p)}</span></li>
            ))}
          </ul>
          <div>
            <p className="font-medium">Read more</p>
            <ul className="mt-3 space-y-2">{f.docs.map(([t, h]) => <li key={h}><Link href={h} className="text-volt-soft underline decoration-volt/30 underline-offset-4 hover:decoration-volt">{t}</Link></li>)}</ul>
          </div>
        </section>
      </main>
      <SiteFooter />
    </>
  );
}

/** A dark editor-like panel with a file name. */
export function Panel({ title, right, children, className = "" }: { title: string; right?: ReactNode; children: ReactNode; className?: string }) {
  return (
    <div className={`overflow-hidden rounded-2xl border border-white/10 bg-[#0e0e12] ${className}`}>
      <div className="flex items-center justify-between gap-3 border-b border-white/10 px-4 py-2.5 font-mono text-xs text-white/50"><span>{title}</span>{right}</div>
      {children}
    </div>
  );
}
