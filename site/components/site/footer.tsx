import Link from "volt-rs/link";

import { M } from "@/lib/data";
import { REPO } from "@/lib/nav";

const COLUMNS: [string, [string, string][]][] = [
  ["Product", [["Features", "/features"], ["Benchmarks", "/benchmarks"], ["Templates", "/templates"], ["Changelog", "/changelog"]]],
  ["Learn", [["Getting started", "/docs/getting-started"], ["Coming from Next.js", "/docs/migrating-from-nextjs"], ["Routing", "/docs/routing"], ["Deployment", "/docs/deployment"]]],
  ["Project", [["GitHub", REPO], ["Issues", `${REPO}/issues`], ["Contributing", `${REPO}/blob/main/CONTRIBUTING.md`], ["Security", `${REPO}/blob/main/SECURITY.md`]]],
];

export function SiteFooter() {
  return (
    <footer className="border-t border-white/10">
      <div className="mx-auto grid max-w-6xl grid-cols-2 gap-10 px-5 py-14 lg:grid-cols-[1.4fr_1fr_1fr_1fr]">
        <div className="col-span-2 lg:col-span-1">
          <Link href="/" className="flex items-center gap-2 font-semibold">
            <span className="size-2.5 rounded-full bg-volt shadow-[0_0_12px_#ffd60a]" />
            volt.rs
          </Link>
          <p className="mt-3 max-w-xs text-sm text-white/50">React on a Rust server. Version {M.volt}, MIT licence. Not affiliated with Vercel or Next.js.</p>
        </div>
        {COLUMNS.map(([title, links]) => (
          <div key={title}>
            <p className="text-sm font-medium text-white">{title}</p>
            <ul className="mt-3 space-y-2 text-sm text-white/50">
              {links.map(([label, href]) => (
                <li key={href}>
                  {href.startsWith("http") ? <a href={href} className="hover:text-white">{label}</a> : <Link href={href} className="hover:text-white">{label}</Link>}
                </li>
              ))}
            </ul>
          </div>
        ))}
      </div>
    </footer>
  );
}
