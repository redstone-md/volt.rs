import type { GetStaticPaths, GetStaticProps } from "next";
import Link from "volt-rs/link";

import { DocsHead } from "@/components/docs-head";
import { DocsShell } from "@/components/docs-shell";
import { type DocPage, pages, type Section, sections } from "@/lib/docs";

type Props = { page: DocPage; sections: Section[]; prev: DocPage | null; next: DocPage | null };

export const getStaticPaths: GetStaticPaths = () => ({
  paths: pages.map((p) => ({ params: { slug: p.slug } })),
  fallback: false,
});

export const getStaticProps: GetStaticProps<Props> = ({ params }) => {
  const i = pages.findIndex((p) => p.slug === params?.slug);
  if (i < 0) return { notFound: true };
  const strip = (p?: DocPage) => (p ? { ...p, html: "", toc: [] } : null);
  return { props: { page: pages[i], sections, prev: strip(pages[i - 1]), next: strip(pages[i + 1]) } };
};

export default function Doc({ page, sections, prev, next }: Props) {
  return (
    <DocsShell sections={sections} current={page.slug} toc={page.toc}>
      <DocsHead title={`${page.title} · volt.rs`} description={page.description} card={`doc-${page.slug}`} path={`/docs/${page.slug}/`} />
      <article>
        <h1 className="text-4xl font-semibold tracking-tight sm:text-5xl">{page.title}</h1>
        <div className="prose mt-8 max-w-3xl" dangerouslySetInnerHTML={{ __html: page.html }} />
      </article>
      <div className="mt-16 grid max-w-3xl gap-4 sm:grid-cols-2">
        {prev ? (
          <Link href={`/docs/${prev.slug}`} className="rounded-2xl border border-white/10 p-5 hover:border-white/30">
            <span className="text-sm text-white/45">Previous</span>
            <span className="mt-1 block font-medium">{prev.title}</span>
          </Link>
        ) : <span />}
        {next && (
          <Link href={`/docs/${next.slug}`} className="rounded-2xl border border-white/10 p-5 text-right hover:border-white/30">
            <span className="text-sm text-white/45">Next</span>
            <span className="mt-1 block font-medium">{next.title}</span>
          </Link>
        )}
      </div>
      <p className="mt-10 max-w-3xl text-sm text-white/40">
        <a href={page.source} className="hover:text-white">Edit this page on GitHub</a>
      </p>
    </DocsShell>
  );
}
