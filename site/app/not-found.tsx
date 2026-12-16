import Link from "volt-rs/link";

import { SiteHeader } from "@/components/site-header";

export const metadata = { title: "Not found", robots: { index: false } };

export default function NotFound() {
  return (
    <>
      <SiteHeader />
      <main className="flex min-h-[100svh] flex-col items-center justify-center px-5 text-center">
        <p className="font-mono text-volt">404</p>
        <h1 className="mt-3 text-4xl font-semibold tracking-tight">This page does not exist</h1>
        <p className="mt-3 text-white/60">The link may be from an older version of the docs.</p>
        <div className="mt-8 flex gap-3">
          <Link href="/docs" className="rounded-full bg-white px-5 py-2 text-sm font-medium text-black">Open the docs</Link>
          <Link href="/" className="rounded-full border border-white/15 px-5 py-2 text-sm">Home</Link>
        </div>
      </main>
    </>
  );
}
