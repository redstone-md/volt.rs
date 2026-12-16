import { MemoryPlayer } from "@/components/bench/memory";
import TodoDemo from "@/components/demos/todo";
import { SiteFooter } from "@/components/site/footer";
import { FEATURES } from "@/lib/features";
import LightRays from "@/components/rb/LightRays";
import BlurText from "@/components/rb/BlurText";
import ShinyText from "@/components/rb/ShinyText";
import StarBorder from "@/components/rb/StarBorder";
import CountUp from "@/components/rb/CountUp";
import SpotlightCard from "@/components/rb/SpotlightCard";
import MagicBento from "@/components/rb/MagicBento";
import DarkVeil from "@/components/rb/DarkVeil";
import { Marquee } from "@/components/magicui/marquee";
import Link from "volt-rs/link";
import { CopyCommand, RUST, TSX, highlight } from "@/components/shared";
import { SiteHeader } from "@/components/site/header";
import { DOCS, IMPORTS, M, TRACE } from "@/lib/data";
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

function Spark() {
  const max = 360, w = 300, h = 90;
  const path = (k: "volt" | "next") => TRACE.map((p, i) => `${i ? "L" : "M"}${(i / 80) * w} ${h - (p[k] / max) * h}`).join("");
  return (
    <svg viewBox={`0 0 ${w} ${h}`} className="mt-auto h-24 w-full" preserveAspectRatio="none" aria-hidden>
      <path d={path("next")} fill="none" stroke="rgba(255,255,255,.35)" strokeWidth="2" vectorEffect="non-scaling-stroke" />
      <path d={path("volt")} fill="none" stroke="#ffd60a" strokeWidth="2.5" vectorEffect="non-scaling-stroke" />
      <line x1="0" x2={w} y1={h - (70 / max) * h} y2={h - (70 / max) * h} stroke="rgba(255,255,255,.4)" strokeDasharray="4 4" vectorEffect="non-scaling-stroke" />
    </svg>
  );
}

const bento = [
  { label: "Memory", title: `${M.peak[0]} MB at peak`, description: `256 connections for 20 s. Next.js peaked at ${M.peak[1]} MB.`, visual: <Spark />, colSpan: 2 },
  { label: "Throughput", title: `${(M.dyn[0] / M.dyn[1]).toFixed(1)}× server renders`, description: "Requests per second on a dynamic page, 64 connections.", visual: <Bars a={M.dyn[0]} b={M.dyn[1]} /> },
  { label: "Static", title: `${fmt(M.stat[0])} req/s`, description: "Prerendered pages served from memory with precomputed headers.", visual: <Bars a={M.stat[0]} b={M.stat[1]} /> },
  { label: "Cold start", title: `${M.start[0]} ms to first page`, description: "Process start to the first rendered response.", visual: <Bars a={M.start[0]} b={M.start[1]} unit=" ms" /> },
  { label: "Deploy", title: "One 12 MB binary", description: `Plus 3.5 MB of assets. Next.js needed ${M.deploy[1]} MB with node_modules.`, visual: <Bars a={M.deploy[0]} b={M.deploy[1]} unit=" MB" />, colSpan: 2 },
  { label: "Overload", title: `p99 ${M.p99_256[0]} ms`, description: "Latency at 256 connections, where Next.js reached 2 s.", visual: <Bars a={M.p99_256[0]} b={M.p99_256[1]} unit=" ms" /> },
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
          <span className="rounded-full bg-volt px-2 py-0.5 text-xs font-semibold text-black">0.0.6</span>
          <ShinyText text={`Measured against Next.js ${M.next} on ${M.date}`} speed={3} />
        </Link>
        <h1 className="max-w-4xl text-5xl font-semibold leading-[1.02] tracking-tight sm:text-7xl md:text-8xl">
          <BlurText text="React on a Rust server" delay={120} animateBy="words" direction="top" className="justify-center" />
        </h1>
        <p className="mt-7 max-w-2xl text-lg text-white/65 sm:text-xl">Your Next.js App Router pages and <code className="font-mono text-white/85">next/*</code> imports, served by one native binary. Rust loaders and actions, React on embedded QuickJS, no Node.js in production.</p>
        <div className="mt-10 flex flex-wrap items-center justify-center gap-4">
          <StarBorder as={Link} href="/docs/getting-started" color="#ffd60a" duration={5}>Start a project</StarBorder>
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

      <section id="numbers" className="mx-auto max-w-6xl px-5 py-28">
        <div className="mb-12 max-w-2xl">
          <h2 className="text-4xl font-semibold tracking-tight sm:text-5xl">Same app, same machine, measured</h2>
          <p className="mt-4 text-white/60">A shadcn/ui todo list with server actions, 4 vCPU, <code className="font-mono">oha</code> for 10 s after a warm-up. volt.rs {M.volt} against Next.js {M.next} on Node.js {M.node}, two runs averaged, {M.date}.</p>
        </div>
        <MagicBento items={bento} columns={4} rowHeight={230} theme="dark" glowColor="#ffd60a" enableStars particleCount={10} textAutoHide={false} />
      </section>

      <section className="mx-auto max-w-6xl px-5 pb-28">
        <div className="mb-8 flex flex-wrap items-end justify-between gap-6">
          <h2 className="max-w-2xl text-4xl font-semibold tracking-tight sm:text-5xl">Memory through an 80 second run</h2>
          <Link href="/benchmarks" className="rounded-full border border-white/15 bg-white/5 px-5 py-2.5 text-sm hover:bg-white/10">Every benchmark</Link>
        </div>
        <MemoryPlayer />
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
          <TodoDemo height="h-[470px]" />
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
        <div className="mt-10 grid grid-cols-2 gap-3 md:grid-cols-4">
          {TEMPLATES.map((t) => (
            <Link key={t.name} href={`/templates/${t.name}`} className="group overflow-hidden rounded-2xl border border-white/10 bg-white/[.03] transition hover:border-white/30">
              <img src={t.shots[0].src} alt="" loading="lazy" className="aspect-[16/10] w-full object-cover object-top opacity-90 transition group-hover:opacity-100" />
              <span className="block px-4 pt-3 font-medium">{t.title}</span>
              <span className="block px-4 pb-4 font-mono text-xs text-white/45">--template {t.name}</span>
            </Link>
          ))}
        </div>
      </section>

      <section className="relative isolate mx-auto mb-24 max-w-6xl overflow-hidden rounded-3xl border border-white/10 px-6 py-24 text-center">
        <div className="absolute inset-0 -z-10"><DarkVeil color="#ffd60a" speed={0.5} brightness={0.9} /></div>
        <h2 className="mx-auto max-w-2xl text-4xl font-semibold tracking-tight sm:text-6xl">One command to a running app</h2>
        <div className="mt-8 flex justify-center"><CopyCommand className="flex items-center gap-4 rounded-full border border-white/20 bg-black/50 px-6 py-3.5 font-mono text-sm backdrop-blur hover:bg-black/70" /></div>
      </section>
      </main>
      <SiteFooter />
    </>
  );
}
