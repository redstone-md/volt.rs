import type { Metadata } from "volt-rs";
import Link from "volt-rs/link";

import { Compare } from "@/components/bench/compare";
import { Constrained } from "@/components/bench/constrained";
import { MemoryPlayer } from "@/components/bench/memory";
import { CopyButton } from "@/components/shared";
import { SiteFooter } from "@/components/site/footer";
import { SiteHeader } from "@/components/site/header";
import { PageHero, Section } from "@/components/site/page-hero";
import { DEPLOY, RELEASES } from "@/lib/bench";
import { ogImage } from "@/lib/og-meta";

export const metadata: Metadata = {
  title: "Benchmarks",
  description: "volt.rs against Next.js on the same app and machine: throughput, latency, memory, start time and deploy size, measured again on every release.",
  ...ogImage("benchmarks", "volt.rs benchmarks"),
};

const latest = RELEASES[0];
const REPRODUCE = `cargo install oha
npm create volt-rs@latest bench-app -- --template default
cd bench-app && npx volt build
PORT=3100 ./target/release/bench-app &
oha -z 10s -c 64 --no-tui http://localhost:3100/
oha -z 10s -c 64 --no-tui http://localhost:3100/about`;

export default function Benchmarks() {
  const deployTotal = (k: "volt" | "next") => DEPLOY[k].reduce((s, [, v]) => s + v, 0);
  const max = deployTotal("next");
  return (
    <>
      <SiteHeader current="benchmarks" />
      <main>
        <PageHero
          title="Measured, not promised"
          lead={`The same todo app with server actions, on 4 vCPU and 16 GB, loaded with oha. volt.rs ${latest.version} against Next.js ${latest.next}, two runs each, ${latest.date}. Every release is measured again before it is tagged.`}
        >
          <a href="#reproduce" className="rounded-full bg-white px-5 py-2.5 text-sm font-medium text-black">Run it yourself</a>
          <Link href="/docs/benchmarks" className="rounded-full border border-white/15 px-5 py-2.5 text-sm hover:bg-white/5">Full method</Link>
        </PageHero>

        <Section id="compare" title="Side by side" lead="Pick a group of metrics, or an older release to see how the numbers moved.">
          <Compare />
        </Section>

        <Section id="memory" title="Memory through a whole run" lead="Resident memory of every server process, second by second: idle, two load phases, a spike to 256 connections, then rest. Press play.">
          <MemoryPlayer />
        </Section>

        <Section id="small" title="On a very small box" lead="The same binary inside a cgroup that limits memory and CPU.">
          <Constrained />
        </Section>

        <Section id="deploy" title="What you deploy">
          <div className="space-y-6 rounded-3xl border border-white/10 bg-white/[.03] p-5 sm:p-8">
            {(["volt", "next"] as const).map((k) => (
              <div key={k}>
                <div className="flex justify-between text-sm"><span className="font-medium">{k === "volt" ? "volt.rs" : "Next.js"}</span><span className="tabular-nums text-white/60">{deployTotal(k)} MB</span></div>
                <div className="mt-2 flex h-3 min-w-3 overflow-hidden rounded-full bg-white/5" style={{ width: `${Math.max(4, (deployTotal(k) / max) * 100)}%` }}>
                  {DEPLOY[k].map(([label, mb], i) => (
                    <div key={label} title={`${label}: ${mb} MB`} className={`${k === "volt" ? (i ? "bg-volt/60" : "bg-volt") : i ? "bg-white/20" : "bg-white/40"}`} style={{ width: `${(mb / deployTotal(k)) * 100}%` }} />
                  ))}
                </div>
                <p className="mt-1.5 text-xs text-white/45">{DEPLOY[k].map(([l, mb]) => `${l} ${mb} MB`).join(", ")}</p>
              </div>
            ))}
            <p className="text-sm text-white/45">node_modules includes development dependencies, as a plain npm install leaves it.</p>
          </div>
        </Section>

        <Section id="reproduce" title="Run it yourself" lead="Numbers depend on the machine. These are the commands behind the tables; the setup and the Next.js port are described in the docs.">
          <div className="overflow-hidden rounded-2xl border border-white/10">
            <div className="flex items-center justify-between border-b border-white/10 px-5 py-3 text-sm text-white/50"><span className="font-mono">bash</span><CopyButton text={REPRODUCE} className="text-white/60 hover:text-white" /></div>
            <pre className="overflow-x-auto p-5 font-mono text-[13px] leading-relaxed text-white/80">{REPRODUCE}</pre>
          </div>
        </Section>
      </main>
      <SiteFooter />
    </>
  );
}
