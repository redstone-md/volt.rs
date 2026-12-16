import type { Metadata } from "volt-rs";
import Link from "volt-rs/link";

import { SiteHeader } from "@/components/site-header";
import { TemplateCard } from "@/components/template-card";
import { TEMPLATES } from "@/lib/templates";

export const metadata: Metadata = {
  title: "Templates",
  description: "Starter apps for volt.rs: a todo list, a React-only site, a blog with share images, accounts with sessions and an admin dashboard.",
};

export default function Templates() {
  return (
    <>
      <SiteHeader current="templates" />
      <main className="mx-auto max-w-6xl px-5 pt-36 pb-24">
        <h1 className="max-w-3xl text-5xl font-semibold tracking-tight sm:text-6xl">Start from a working app</h1>
        <p className="mt-5 max-w-2xl text-lg text-white/60">
          Every template is a complete project with its own README that maps each feature to the file that implements it. Pick one, run the command and open{" "}
          <code className="font-mono text-white/80">localhost:3000</code>.
        </p>
        <nav className="mt-8 flex flex-wrap gap-2" aria-label="Templates">
          {TEMPLATES.map((t) => (
            <a key={t.name} href={`#${t.name}`} className="rounded-full border border-white/15 bg-white/5 px-4 py-1.5 font-mono text-sm text-white/75 hover:border-white/35 hover:text-white">
              {t.name}
            </a>
          ))}
        </nav>
        <div className="mt-14 space-y-8">
          {TEMPLATES.map((t) => (
            <section key={t.name} id={t.name} className="scroll-mt-28">
              <TemplateCard t={t} />
            </section>
          ))}
        </div>
        <p className="mt-14 max-w-2xl text-white/55">
          <code className="font-mono text-white/75">volt new my-app --template &lt;name&gt;</code> scaffolds the same projects from the Rust CLI. See{" "}
          <Link href="/docs/getting-started" className="text-volt-soft underline underline-offset-4">Getting started</Link> for the requirements.
        </p>
      </main>
    </>
  );
}
