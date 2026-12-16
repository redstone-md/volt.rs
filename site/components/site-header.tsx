import Link from "volt-rs/link";

export const REPO = "https://github.com/redstone-md/volt.rs";

/** Floating glass navigation shared by the landing page and the docs. */
export function SiteHeader({ current }: { current?: "docs" | "templates" }) {
  const link = (name: string) => (current === name ? "text-white" : "hover:text-white");
  return (
    <header className="fixed inset-x-0 top-4 z-50 mx-auto flex w-[min(1100px,calc(100%-2rem))] items-center justify-between rounded-full border border-white/10 bg-black/50 px-5 py-2.5 backdrop-blur-xl">
      <Link href="/" className="flex items-center gap-2 font-semibold">
        <span className="size-2.5 rounded-full bg-volt shadow-[0_0_12px_#ffd60a]" />
        volt.rs
      </Link>
      <nav className="hidden gap-7 text-sm text-white/60 md:flex">
        <Link className="hover:text-white" href="/#numbers">Benchmarks</Link>
        <Link className={link("templates")} href="/templates">Templates</Link>
        <Link className={link("docs")} href="/docs">Docs</Link>
        <a className="hover:text-white" href={REPO}>GitHub</a>
      </nav>
      <Link href="/docs/getting-started" className="rounded-full bg-white px-4 py-1.5 text-sm font-medium text-black hover:bg-volt-soft">
        Get started
      </Link>
    </header>
  );
}
