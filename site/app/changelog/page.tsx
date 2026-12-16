import type { Metadata } from "volt-rs";

import { ChangelogList } from "@/components/changelog/list";
import { SiteFooter } from "@/components/site/footer";
import { SiteHeader } from "@/components/site/header";
import { PageHero } from "@/components/site/page-hero";
import { REPO } from "@/lib/nav";
import { ogImage } from "@/lib/og-meta";

export const metadata: Metadata = { title: "Changelog", description: "Every volt.rs release and what changed in it, generated from CHANGELOG.md.", ...ogImage("changelog", "volt.rs changelog") };

export default function Changelog() {
  return (
    <>
      <SiteHeader current="changelog" />
      <main>
        <PageHero title="Changelog" lead="What changed in each release, from CHANGELOG.md in the repository. Unreleased entries are on main and go out with the next tag.">
          <a href={`${REPO}/releases`} className="rounded-full border border-white/15 px-5 py-2.5 text-sm hover:bg-white/5">Releases on GitHub</a>
        </PageHero>
        <div className="mx-auto max-w-6xl px-5 pb-24"><ChangelogList /></div>
      </main>
      <SiteFooter />
    </>
  );
}
