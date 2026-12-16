"use client";

import { useEffect, useState } from "react";
import Link from "volt-rs/link";

import { NAV, REPO, type Section } from "@/lib/nav";

/** Floating glass navigation shared by every page, with a full-screen menu on small screens. */
export function SiteHeader({ current }: { current?: Section }) {
  const [open, setOpen] = useState(false);
  useEffect(() => {
    document.documentElement.style.overflow = open ? "hidden" : "";
    const close = (e: KeyboardEvent) => e.key === "Escape" && setOpen(false);
    window.addEventListener("keydown", close);
    return () => window.removeEventListener("keydown", close);
  }, [open]);

  return (
    <>
      <header className="fixed inset-x-0 top-4 z-50 mx-auto flex w-[min(1100px,calc(100%-2rem))] items-center justify-between rounded-full border border-white/10 bg-black/55 py-2 pr-2 pl-5 backdrop-blur-xl">
        <Link href="/" className="flex items-center gap-2 font-semibold" onClick={() => setOpen(false)}>
          <span className="size-2.5 rounded-full bg-volt shadow-[0_0_12px_#ffd60a]" />
          volt.rs
        </Link>
        <nav className="hidden items-center gap-1 text-sm lg:flex" aria-label="Main">
          {NAV.map((n) => (
            <Link
              key={n.id}
              href={n.href}
              aria-current={current === n.id ? "page" : undefined}
              className={`rounded-full px-3.5 py-1.5 transition ${current === n.id ? "bg-white/10 text-white" : "text-white/60 hover:text-white"}`}
            >
              {n.label}
            </Link>
          ))}
        </nav>
        <div className="flex items-center gap-2">
          <a href={REPO} className="hidden rounded-full px-3 py-1.5 text-sm text-white/60 hover:text-white sm:block">GitHub</a>
          <Link href="/docs/getting-started" className="rounded-full bg-white px-4 py-1.5 text-sm font-medium text-black hover:bg-volt-soft">
            Get started
          </Link>
          <button
            type="button"
            className="grid size-9 place-items-center rounded-full border border-white/15 lg:hidden"
            aria-expanded={open}
            aria-controls="mobile-menu"
            aria-label={open ? "Close menu" : "Open menu"}
            onClick={() => setOpen(!open)}
          >
            <span className="relative block h-3 w-4" aria-hidden>
              <i className={`absolute left-0 h-px w-4 bg-white transition ${open ? "top-1.5 rotate-45" : "top-0"}`} />
              <i className={`absolute top-1.5 left-0 h-px w-4 bg-white transition ${open ? "opacity-0" : ""}`} />
              <i className={`absolute left-0 h-px w-4 bg-white transition ${open ? "top-1.5 -rotate-45" : "top-3"}`} />
            </span>
          </button>
        </div>
      </header>
      <div
        id="mobile-menu"
        hidden={!open}
        className="fixed inset-0 z-40 bg-ink/95 px-6 pt-28 backdrop-blur-xl lg:hidden"
      >
        <nav className="flex flex-col" aria-label="Main">
          {NAV.map((n) => (
            <Link
              key={n.id}
              href={n.href}
              onClick={() => setOpen(false)}
              className={`border-b border-white/10 py-4 text-2xl font-medium ${current === n.id ? "text-volt" : "text-white"}`}
            >
              {n.label}
            </Link>
          ))}
          <a href={REPO} className="py-4 text-2xl font-medium text-white/60">GitHub</a>
        </nav>
      </div>
    </>
  );
}
