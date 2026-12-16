import type { Metadata } from "volt-rs";
import Link from "volt-rs/link";

import SpotlightCard from "@/components/rb/SpotlightCard";
import { SiteFooter } from "@/components/site/footer";
import { SiteHeader } from "@/components/site/header";
import { PageHero } from "@/components/site/page-hero";
import { FEATURES, SNIPPETS } from "@/lib/features";
import { ogImage } from "@/lib/og-meta";

export const metadata: Metadata = {
  title: "Features",
  description: "What volt.rs does: Rust loaders and actions with generated types, Next.js compatibility, static and ISR rendering, share images, and a single binary to deploy.",
  ...ogImage("features", "volt.rs features"),
};

const TRY: Record<string, string> = {
  "rust-backend": "Edit a Rust struct, read the generated TypeScript",
  nextjs: "Search 39 Next.js features and what they become",
  rendering: "Send requests to a cached page and watch it refresh",
  seo: "Type a title and get the share card",
  deploy: "Click through the build output",
};

export default function Features() {
  return (
    <>
      <SiteHeader current="features" />
      <main>
        <PageHero title="Next.js on the front, Rust behind it" lead="Each page below explains one part of volt.rs and has something to try: an editor, a simulator or a searchable table." />
        <div className="mx-auto grid max-w-6xl grid-cols-1 gap-4 px-5 pb-24 md:grid-cols-2">
          {FEATURES.map((f, i) => (
            <Link key={f.slug} href={`/features/${f.slug}`} className={`min-w-0 ${i === 0 ? "md:col-span-2" : ""}`}>
              <SpotlightCard className={`flex h-full min-w-0 flex-col gap-6 rounded-3xl border border-white/10 bg-white/[.03] !p-7 transition hover:border-white/25 ${i === 0 ? "lg:grid lg:grid-cols-2 lg:items-center" : ""}`} spotlightColor="rgba(255,214,10,0.12)">
                <div>
                  <h2 className="text-2xl font-semibold tracking-tight">{f.title}</h2>
                  <p className="mt-2 max-w-xl text-white/60">{f.short}</p>
                  <p className="mt-5 text-sm text-volt">{TRY[f.slug]}</p>
                </div>
                <pre className="mt-auto overflow-x-auto rounded-2xl border border-white/10 bg-black/40 p-4 font-mono text-[12.5px] leading-6 lg:mt-0">
                  {SNIPPETS[f.slug].map((l, n) => <span key={n} className={`block min-h-6 ${l.startsWith("#[") ? "text-volt" : l.startsWith("//") || l.startsWith("$") ? "text-white/40" : "text-white/80"}`}>{l}</span>)}
                </pre>
              </SpotlightCard>
            </Link>
          ))}
        </div>
      </main>
      <SiteFooter />
    </>
  );
}
