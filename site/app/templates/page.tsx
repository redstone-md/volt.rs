import type { Metadata } from "volt-rs";
import Link from "volt-rs/link";

import { PageHero, Section } from "@/components/site/page-hero";
import { SiteFooter } from "@/components/site/footer";
import { SiteHeader } from "@/components/site/header";
import { TEMPLATES } from "@/lib/templates";
import { ogImage } from "@/lib/og-meta";

export const metadata: Metadata = {
  title: "Templates",
  description: "Eight starter apps for volt.rs, from a todo list to an online store, each with a live demo you can click through.",
  ...ogImage("templates", "volt.rs templates"),
};

// What each template has, for the comparison table. Columns follow TEMPLATES order.
const MATRIX: [string, string[]][] = [
  ["Rust server", ["default", "blog", "auth", "dashboard", "fullstack", "saas", "store"]],
  ["Static export", ["web"]],
  ["Accounts and sessions", ["auth", "fullstack", "saas", "store"]],
  ["GitHub, Google, Discord sign-in", ["fullstack", "saas", "store"]],
  ["SQL or MongoDB, Redis", ["fullstack", "saas", "store"]],
  ["Teams and roles", ["saas"]],
  ["Payments", ["saas", "store"]],
  ["Admin area", ["auth", "dashboard", "fullstack", "saas", "store"]],
  ["Share images and feeds", ["blog"]],
];

export default function Templates() {
  return (
    <>
      <SiteHeader current="templates" />
      <main>
        <PageHero
          title="Start from a working app"
          lead="Every template is a complete project with a README that maps each feature to its files. Open one to click through its pages right here, with the server calls it would make listed underneath."
        />
        <div className="mx-auto grid max-w-6xl gap-4 px-5 sm:grid-cols-2 lg:grid-cols-4">
          {TEMPLATES.map((t) => (
            <Link key={t.name} href={`/templates/${t.name}`} className="group flex flex-col overflow-hidden rounded-2xl border border-white/10 bg-white/[.03] transition hover:border-white/30">
              <div className="relative overflow-hidden border-b border-white/10">
                <img src={t.shots[0].src} alt="" loading="lazy" className="aspect-[16/10] w-full object-cover object-top transition duration-500 group-hover:scale-[1.03]" />
                <span className="absolute right-3 bottom-3 rounded-full bg-black/70 px-3 py-1 text-xs text-white opacity-0 backdrop-blur transition group-hover:opacity-100">Open live demo</span>
              </div>
              <div className="flex flex-1 flex-col p-5">
                <div className="flex items-baseline justify-between gap-3">
                  <span className="min-w-0 text-lg font-medium">{t.title}</span>
                  <code className="shrink-0 font-mono text-xs text-volt">{t.name}</code>
                </div>
                <p className="mt-2 line-clamp-3 text-sm text-white/55">{t.summary}</p>
                <p className="mt-auto pt-4 text-xs text-white/40">Needs {t.needs}</p>
              </div>
            </Link>
          ))}
        </div>

        <Section title="Which one to pick" lead="Templates build on each other: blog, auth and dashboard on default; saas and store on fullstack.">
          <div className="overflow-x-auto rounded-2xl border border-white/10">
            <table className="w-full min-w-[720px] text-sm">
              <thead className="bg-white/[.04]">
                <tr>
                  <th className="sticky left-0 z-10 w-32 bg-[#0d0d10] px-3 py-3 text-left font-medium sm:w-auto sm:px-4" />
                  {TEMPLATES.map((t) => <th key={t.name} className="px-3 py-3 font-mono text-xs font-normal text-white/70"><Link href={`/templates/${t.name}`} className="hover:text-white">{t.name}</Link></th>)}
                </tr>
              </thead>
              <tbody className="divide-y divide-white/[.07]">
                {MATRIX.map(([label, has]) => (
                  <tr key={label}>
                    <td className="sticky left-0 z-10 w-32 bg-[#0b0b0e] px-3 py-3 text-xs text-white/75 sm:w-auto sm:px-4 sm:text-sm">{label}</td>
                    {TEMPLATES.map((t) => <td key={t.name} className="px-3 py-3 text-center">{has.includes(t.name) ? <span className="text-volt" aria-label="yes">●</span> : <span className="text-white/15" aria-label="no">·</span>}</td>)}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <p className="mt-6 text-white/55">
            <code className="font-mono text-white/75">volt new my-app --template &lt;name&gt;</code> scaffolds the same projects from the Rust CLI. See{" "}
            <Link href="/docs/getting-started" className="text-volt-soft underline underline-offset-4">Getting started</Link>.
          </p>
        </Section>
      </main>
      <SiteFooter />
    </>
  );
}
