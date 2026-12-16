import type { Metadata } from "volt-rs";
import Link from "volt-rs/link";

import SpotlightCard from "@/components/rb/SpotlightCard";
import { SiteFooter } from "@/components/site/footer";
import { SiteHeader } from "@/components/site/header";
import { PageHero } from "@/components/site/page-hero";
import { FEATURES } from "@/lib/features";

export const metadata: Metadata = {
  title: "Features",
  description: "What volt.rs does: Rust loaders and actions with generated types, Next.js compatibility, static and ISR rendering, share images, and a single binary to deploy.",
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
        <div className="mx-auto grid max-w-6xl gap-4 px-5 pb-24 md:grid-cols-2">
          {FEATURES.map((f, i) => (
            <Link key={f.slug} href={`/features/${f.slug}`} className={i === 0 ? "md:col-span-2" : ""}>
              <SpotlightCard className="h-full rounded-3xl border border-white/10 bg-white/[.03] !p-7 transition hover:border-white/25" spotlightColor="rgba(255,214,10,0.12)">
                <h2 className="text-2xl font-semibold tracking-tight">{f.title}</h2>
                <p className="mt-2 max-w-xl text-white/60">{f.short}</p>
                <p className="mt-8 text-sm text-volt">{TRY[f.slug]}</p>
              </SpotlightCard>
            </Link>
          ))}
        </div>
      </main>
      <SiteFooter />
    </>
  );
}
