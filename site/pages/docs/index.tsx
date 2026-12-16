import type { GetStaticProps } from "next";
import Link from "volt-rs/link";

import { DocsHead } from "@/components/docs-head";
import { DocsShell } from "@/components/docs-shell";
import { pages, type Section, sections } from "@/lib/docs";

type Card = { slug: string; title: string; description: string };
type Props = { sections: Section[]; groups: { name: string; cards: Card[] }[] };

export const getStaticProps: GetStaticProps<Props> = () => ({
  props: {
    sections,
    groups: sections.map((s) => ({
      name: s.name,
      cards: s.pages.map(({ slug }) => {
        const p = pages.find((x) => x.slug === slug)!;
        return { slug, title: p.title, description: p.description };
      }),
    })),
  },
});

export default function DocsIndex({ sections, groups }: Props) {
  return (
    <DocsShell sections={sections}>
      <DocsHead title="Documentation · volt.rs" description="Guides for volt.rs: routing, Rust loaders and actions, static export, deployment and migrating from Next.js." card="docs" path="/docs/" />
      <h1 className="text-4xl font-semibold tracking-tight sm:text-5xl">Documentation</h1>
      <p className="mt-4 max-w-2xl text-lg text-white/60">
        Start with the first app, then read the guide for the part you are building. Every page here is generated from <code className="font-mono text-white/80">docs/</code> in the repository.
      </p>
      {groups.map((g) => (
        <section key={g.name} className="mt-12">
          <h2 className="mb-4 text-lg font-medium text-white/80">{g.name}</h2>
          <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
            {g.cards.map((c) => (
              <Link key={c.slug} href={`/docs/${c.slug}`} className="flex flex-col rounded-2xl border border-white/10 bg-white/[.03] p-5 transition hover:border-white/25">
                <span className="block font-medium">{c.title}</span>
                <span className="mt-1.5 line-clamp-2 text-sm text-white/50">{c.description}</span>
              </Link>
            ))}
          </div>
        </section>
      ))}
    </DocsShell>
  );
}
