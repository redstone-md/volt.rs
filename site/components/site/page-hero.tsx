import type { ReactNode } from "react";

/** Opening block of an inner page: a large title, one paragraph and optional actions. */
export function PageHero({ title, lead, children }: { title: ReactNode; lead: ReactNode; children?: ReactNode }) {
  return (
    <section className="relative isolate overflow-hidden">
      <div aria-hidden className="absolute -top-40 left-1/2 -z-10 h-[520px] w-[900px] -translate-x-1/2 rounded-full bg-[radial-gradient(closest-side,rgba(255,214,10,0.13),transparent)]" />
      <div className="mx-auto max-w-6xl px-5 pt-36 pb-14 sm:pt-44">
        <h1 className="max-w-4xl text-5xl leading-[1.02] font-semibold tracking-tight text-balance sm:text-7xl">{title}</h1>
        <p className="mt-6 max-w-2xl text-lg text-white/60 sm:text-xl">{lead}</p>
        {children && <div className="mt-9 flex flex-wrap items-center gap-3">{children}</div>}
      </div>
    </section>
  );
}

/** A page section with a heading and an optional paragraph under it. */
export function Section({ id, title, lead, children, className = "" }: { id?: string; title: ReactNode; lead?: ReactNode; children: ReactNode; className?: string }) {
  return (
    <section id={id} className={`mx-auto max-w-6xl scroll-mt-28 px-5 py-16 sm:py-20 ${className}`}>
      <h2 className="max-w-3xl text-3xl font-semibold tracking-tight sm:text-5xl">{title}</h2>
      {lead && <p className="mt-4 max-w-2xl text-white/60">{lead}</p>}
      <div className="mt-10">{children}</div>
    </section>
  );
}
