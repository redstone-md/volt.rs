import type { ReactNode } from "react";
import Link from "volt-rs/link";

import { CodeCopy } from "@/components/docs-copy";
import { SiteFooter } from "@/components/site/footer";
import { SiteHeader } from "@/components/site/header";
import type { Section, TocEntry } from "@/lib/docs";

function Nav({ sections, current }: { sections: Section[]; current?: string }) {
  return (
    <nav className="space-y-7 text-sm">
      {sections.map((s) => (
        <div key={s.name}>
          <p className="mb-2 font-medium text-white">{s.name}</p>
          <ul className="space-y-0.5 border-l border-white/10">
            {s.pages.map((p) => (
              <li key={p.slug}>
                <Link
                  href={`/docs/${p.slug}`}
                  aria-current={p.slug === current ? "page" : undefined}
                  className={
                    p.slug === current
                      ? "-ml-px block border-l border-volt py-1 pl-4 text-volt"
                      : "-ml-px block border-l border-transparent py-1 pl-4 text-white/55 hover:border-white/40 hover:text-white"
                  }
                >
                  {p.title.split(":")[0].split(",")[0]}
                </Link>
              </li>
            ))}
          </ul>
        </div>
      ))}
    </nav>
  );
}

/** Three-column documentation layout: sections, the page, and its headings. */
export function DocsShell({ sections, current, toc, children }: { sections: Section[]; current?: string; toc?: TocEntry[]; children: ReactNode }) {
  return (
    <>
      <SiteHeader current="docs" />
      <div className="mx-auto grid max-w-6xl grid-cols-1 gap-10 px-5 pt-28 pb-24 lg:grid-cols-[200px_minmax(0,1fr)] xl:grid-cols-[200px_minmax(0,1fr)_200px]">
        <aside className="hidden lg:block">
          <div className="sticky top-28 max-h-[calc(100vh-8rem)] overflow-y-auto pb-8">
            <Nav sections={sections} current={current} />
          </div>
        </aside>
        <div className="min-w-0">
          <details className="mb-3 rounded-2xl border border-white/10 bg-white/[.03] lg:hidden">
            <summary className="cursor-pointer px-4 py-3 text-sm text-white/70">All guides</summary>
            <div className="border-t border-white/10 px-4 py-5">
              <Nav sections={sections} current={current} />
            </div>
          </details>
          {toc && toc.length > 0 && (
            <details className="mb-8 rounded-2xl border border-white/10 bg-white/[.03] xl:hidden">
              <summary className="cursor-pointer px-4 py-3 text-sm text-white/70">On this page</summary>
              <ul className="space-y-1.5 border-t border-white/10 px-4 py-4 text-sm">
                {toc.map((t) => <li key={t.id} className={t.depth === 3 ? "pl-3" : ""}><a href={`#${t.id}`} className="text-white/55 hover:text-white">{t.text}</a></li>)}
              </ul>
            </details>
          )}
          {children}
          <CodeCopy page={current} />
        </div>
        {toc && toc.length > 0 && (
          <aside className="hidden xl:block">
            <div className="sticky top-28 max-h-[calc(100vh-8rem)] overflow-y-auto text-sm">
              <p className="mb-3 font-medium text-white">On this page</p>
              <ul className="space-y-1.5">
                {toc.map((t) => (
                  <li key={t.id} className={t.depth === 3 ? "pl-3" : ""}>
                    <a href={`#${t.id}`} className="text-white/50 hover:text-white">{t.text}</a>
                  </li>
                ))}
              </ul>
            </div>
          </aside>
        )}
      </div>
      <SiteFooter />
    </>
  );
}
