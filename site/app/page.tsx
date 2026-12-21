import { MemoryPlayer } from "@/components/bench/memory";
import TodoDemo from "@/components/demos/todo";
import { SiteFooter } from "@/components/site/footer";
import { FEATURES } from "@/lib/features";
import LightRays from "@/components/rb/LightRays";
import ShinyText from "@/components/rb/ShinyText";
import CountUp from "@/components/rb/CountUp";
import SpotlightCard from "@/components/rb/SpotlightCard";
import { Marquee } from "@/components/magicui/marquee";
import Link from "volt-rs/link";
import { CopyCommand, RUST, TSX, highlight } from "@/components/shared";
import { SiteHeader } from "@/components/site/header";
import { DOCS, IMPORTS, M } from "@/lib/data";
import { TEMPLATES } from "@/lib/templates";

const fmt = (n: number) => n.toLocaleString("en-US");

function Bars({ a, b, unit = "" }: { a: number; b: number; unit?: string }) {
  const m = Math.max(a, b);
  return (
    <div className="mt-auto space-y-2 text-xs">
      {[["volt.rs", a, "bg-volt"], ["Next.js", b, "bg-white/25"]].map(([n, v, c]) => (
        <div key={n as string} className="grid grid-cols-[4rem_1fr_4.5rem] items-center gap-2">
          <span className="text-white/60">{n}</span>
          <span className="h-2 rounded-full bg-white/5"><span className={`block h-full rounded-full ${c}`} style={{ width: `${((v as number) / m) * 100}%` }} /></span>
          <span className="text-right tabular-nums text-white/80">{fmt(v as number)}{unit}</span>
        </div>
      ))}
    </div>
  );
}

const compare = [
  { label: "Server-rendered pages", title: `${(M.dyn[0] / M.dyn[1]).toFixed(1)}× the requests`, visual: <Bars a={M.dyn[0]} b={M.dyn[1]} /> },
  { label: "Static pages", title: `${fmt(M.stat[0])} req/s`, visual: <Bars a={M.stat[0]} b={M.stat[1]} /> },
  { label: "p99 at 256 connections", title: `${M.p99_256[0]} ms`, visual: <Bars a={M.p99_256[0]} b={M.p99_256[1]} unit=" ms" /> },
  { label: "What you deploy", title: "One 12 MB binary", visual: <Bars a={M.deploy[0]} b={M.deploy[1]} unit=" MB" /> },
];

export default function Home() {
  return (
    <>
      <SiteHeader />
      <main>

      <section className="relative isolate flex min-h-[100svh] flex-col items-center justify-center overflow-hidden px-5 pt-28 pb-16 text-center">
        <div className="absolute inset-0 -z-10">
          <LightRays raysOrigin="top-center" raysColor="#ffe9a3" raysSpeed={0.8} lightSpread={0.9} rayLength={1.6} followMouse mouseInfluence={0.08} noiseAmount={0.05} distortion={0.04} />
        </div>
        <div className="absolute inset-x-0 bottom-0 -z-10 h-48 bg-gradient-to-b from-transparent to-ink" />
        <Link href="/benchmarks" className="mb-8 inline-flex items-center gap-2 rounded-full border border-white/15 bg-white/5 px-4 py-1.5 text-sm backdrop-blur">
          <span className="rounded-full bg-volt px-2 py-0.5 text-xs font-semibold text-black">{M.volt}</span>
          <ShinyText text={`Measured against Next.js ${M.next} on ${M.date}`} speed={3} />
        </Link>
        <h1 className="max-w-4xl text-5xl font-semibold leading-[1.02] tracking-tight sm:text-7xl md:text-8xl">
          React on a Rust server
        </h1>
        <p className="mt-7 max-w-2xl text-lg text-white/65 sm:text-xl">Your Next.js App Router pages and <code className="font-mono text-white/85">next/*</code> imports, served by one native binary. Rust loaders and actions, React on embedded QuickJS, no Node.js in production.</p>
        <div className="mt-10 flex flex-wrap items-center justify-center gap-4">
          <Link href="/docs/getting-started" className="rounded-full bg-volt px-6 py-3 text-sm font-semibold text-black shadow-[0_0_40px_-8px_rgba(255,214,10,0.7)] transition hover:bg-volt-soft">Start a project</Link>
          <Link href="/templates" className="rounded-full border border-white/15 px-5 py-3 text-sm backdrop-blur hover:bg-white/10">Try a template</Link>
          <CopyCommand className="flex items-center gap-4 rounded-full border border-white/15 bg-white/5 px-5 py-3 font-mono text-sm backdrop-blur hover:bg-white/10" />
        </div>
        <div className="mt-16 grid w-full max-w-4xl grid-cols-2 gap-px overflow-hidden rounded-2xl border border-white/10 bg-white/10 backdrop-blur md:grid-cols-4">
          {[[M.dyn[0], " req/s", "server-rendered"], [M.peak[0], " MB", "peak memory"], [M.start[0], " ms", "cold start"], [M.stat[0], " req/s", "static pages"]].map(([v, u, l]) => (
            <div key={l as string} className="bg-black/50 px-5 py-6 text-left">
              <div className="text-3xl font-semibold tabular-nums sm:text-4xl"><CountUp to={v as number} separator="," duration={2.2} /><span className="ml-1 text-base font-normal text-white/50">{(u as string).trim()}</span></div>
              <div className="mt-1 text-sm text-white/50">{l}</div>
            </div>
          ))}
        </div>
      </section>

      <section className="border-y border-white/5 py-8">
        <p className="mb-5 text-center text-sm text-white/45">Imports that work unchanged</p>
        <Marquee pauseOnHover className="[--duration:40s] [--gap:3rem]">
          {IMPORTS.map((i) => <span key={i} className="font-mono text-lg text-white/70">{i}</span>)}
        </Marquee>
      </section>

      <section id="numbers" className="mx-auto max-w-6xl px-5 py-24 sm:py-28">
        <div className="flex flex-wrap items-end justify-between gap-6">
          <div className="max-w-2xl">
            <h2 className="text-4xl font-semibold tracking-tight sm:text-5xl">Same app, same machine, measured</h2>
            <p className="mt-4 text-white/60">A shadcn/ui todo list with server actions, 4 vCPU, <code className="font-mono">oha</code> for 10 s after a warm-up. volt.rs {M.volt} against Next.js {M.next} on Node.js {M.node}, two runs averaged, {M.date}.</p>
          </div>
          <Link href="/benchmarks" className="rounded-full border border-white/15 bg-white/5 px-5 py-2.5 text-sm hover:bg-white/10">Every benchmark</Link>
        </div>
        <div className="mt-10 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
          {compare.map((c) => (
            <div key={c.label} className="flex min-h-44 flex-col rounded-2xl border border-white/10 bg-white/[.03] p-5">
              <div className="text-sm text-white/50">{c.label}</div>
              <div className="mt-1 mb-5 text-xl font-semibold tracking-tight">{c.title}</div>
              {c.visual}
            </div>
          ))}
        </div>
        <div className="mt-3"><MemoryPlayer /></div>
      </section>

      <section id="code" className="mx-auto max-w-6xl px-5 pb-28">
        <h2 className="max-w-2xl text-4xl font-semibold tracking-tight sm:text-5xl">Rust on the server, React in the page</h2>
        <p className="mt-4 max-w-2xl text-white/60">The default template, running below. Add a todo or tick one off and the log shows the Rust loader and action the real server runs.</p>
        <div className="mt-10 grid grid-cols-1 gap-5 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)]">
          <div className="space-y-5">
            {[["server/main.rs", RUST], ["app/page.tsx", TSX]].map(([f, src]) => (
              <div key={f} className="overflow-hidden rounded-2xl border border-white/10 bg-[#0e0e12]">
                <div className="border-b border-white/10 px-4 py-2.5 font-mono text-xs text-white/50">{f}</div>
                <pre className="overflow-x-auto p-4 font-mono text-[12.5px] leading-relaxed text-white/80" dangerouslySetInnerHTML={{ __html: highlight(src, "text-volt", "text-emerald-300") }} />
              </div>
            ))}
          </div>
          <TodoDemo height="h-[540px]" />
        </div>
      </section>

      <section className="mx-auto max-w-6xl px-5 pb-28">
        <h2 className="max-w-2xl text-4xl font-semibold tracking-tight sm:text-5xl">What you get</h2>
        <div className="mt-10 grid gap-4 md:grid-cols-2 lg:grid-cols-3">
          {FEATURES.map((f) => (
            <Link key={f.slug} href={`/features/${f.slug}`}>
              <SpotlightCard className="h-full rounded-2xl border border-white/10 bg-white/[.03] !p-6 transition hover:border-white/25" spotlightColor="rgba(255,214,10,0.14)">
                <div className="text-lg font-medium">{f.title}</div>
                <div className="mt-2 text-sm text-white/55">{f.short}</div>
              </SpotlightCard>
            </Link>
          ))}
          <Link href="/docs">
            <SpotlightCard className="h-full rounded-2xl border border-dashed border-white/15 !p-6 transition hover:border-white/30" spotlightColor="rgba(255,214,10,0.14)">
              <div className="text-lg font-medium">Documentation</div>
              <div className="mt-2 text-sm text-white/55">{DOCS.length} guides, from the first app to deployment.</div>
            </SpotlightCard>
          </Link>
        </div>
      </section>

      <section className="mx-auto max-w-6xl px-5 pb-28">
        <div className="flex flex-wrap items-end justify-between gap-6">
          <div className="max-w-2xl">
            <h2 className="text-4xl font-semibold tracking-tight sm:text-5xl">Start from a template</h2>
            <p className="mt-4 text-white/60">{TEMPLATES.length} complete apps, from a todo list to an online store. Each one runs live on its page.</p>
          </div>
          <Link href="/templates" className="rounded-full border border-white/15 bg-white/5 px-5 py-2.5 text-sm hover:bg-white/10">Compare templates</Link>
        </div>
        <div className="mt-10 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
          {TEMPLATES.map((t) => (
            <Link key={t.name} href={`/templates/${t.name}`} className="group overflow-hidden rounded-2xl border border-white/10 bg-white/[.03] transition hover:border-white/30">
              <img src={t.shots[0].src} alt="" width={t.shots[0].width} height={t.shots[0].height} loading="lazy" className="aspect-[16/10] w-full bg-white/5 object-cover object-top transition duration-500 group-hover:scale-[1.03]" />
              <span className="flex items-baseline justify-between gap-3 px-4 py-3"><span className="font-medium">{t.title}</span><code className="shrink-0 font-mono text-xs text-white/45">{t.name}</code></span>
            </Link>
          ))}
        </div>
      </section>

      <div className="mx-auto max-w-6xl px-5 pb-24">
        <section className="relative isolate overflow-hidden rounded-3xl border border-white/10 bg-[radial-gradient(ellipse_at_top,rgba(255,214,10,0.16),transparent_60%)] px-6 py-20 text-center sm:py-24">
          <h2 className="mx-auto max-w-2xl text-4xl font-semibold tracking-tight sm:text-6xl">One command to a running app</h2>
          <p className="mx-auto mt-5 max-w-xl text-white/60">Pick the default todo list or any template, then read the guide while it installs.</p>
          <div className="mt-9 flex flex-wrap items-center justify-center gap-3">
            <CopyCommand className="flex max-w-full items-center gap-4 rounded-full border border-white/20 bg-black/50 px-6 py-3.5 font-mono text-sm hover:bg-black/70" />
            <Link href="/docs/getting-started" className="rounded-full bg-volt px-6 py-3.5 text-sm font-semibold text-black hover:bg-volt-soft">Read the guide</Link>
            <Link href="/templates" className="rounded-full border border-white/15 px-6 py-3.5 text-sm hover:bg-white/10">Browse templates</Link>
          </div>
        </section>
      </div>
      </main>
      <SiteFooter />
    </>
  );
}
