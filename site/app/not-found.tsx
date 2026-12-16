import Link from "volt-rs/link";

import { SiteFooter } from "@/components/site/footer";
import { SiteHeader } from "@/components/site/header";
import { NAV } from "@/lib/nav";

export const metadata = { title: "Not found", robots: { index: false } };

export default function NotFound() {
  return (
    <>
      <SiteHeader />
      <main className="relative isolate flex min-h-[80svh] flex-col items-center justify-center overflow-hidden px-5 pt-28 pb-20 text-center">
        <div aria-hidden className="absolute -top-40 left-1/2 -z-10 h-[520px] w-[900px] -translate-x-1/2 rounded-full bg-[radial-gradient(closest-side,rgba(255,214,10,0.13),transparent)]" />
        <p className="font-mono text-volt">404</p>
        <h1 className="mt-3 text-5xl font-semibold tracking-tight sm:text-6xl">This page does not exist</h1>
        <p className="mt-4 max-w-md text-white/60">The link may be from an older version of the site. One of these is probably what you were after.</p>
        <nav className="mt-9 flex flex-wrap justify-center gap-3" aria-label="Sections">
          <Link href="/" className="rounded-full bg-volt px-5 py-2.5 text-sm font-semibold text-black hover:bg-volt-soft">Home</Link>
          {NAV.map((n) => <Link key={n.id} href={n.href} className="rounded-full border border-white/15 px-5 py-2.5 text-sm hover:bg-white/10">{n.label}</Link>)}
        </nav>
      </main>
      <SiteFooter />
    </>
  );
}
