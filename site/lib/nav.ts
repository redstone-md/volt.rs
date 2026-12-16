export const REPO = "https://github.com/redstone-md/volt.rs";
/** Where the site is published; keep in step with `[site] url` in volt.toml and public/CNAME. */
export const SITE = "https://volt.but.red";

export type Section = "features" | "benchmarks" | "templates" | "docs" | "changelog";

/** Top-level sections, in menu order. */
export const NAV: { id: Section; label: string; href: string }[] = [
  { id: "features", label: "Features", href: "/features" },
  { id: "benchmarks", label: "Benchmarks", href: "/benchmarks" },
  { id: "templates", label: "Templates", href: "/templates" },
  { id: "docs", label: "Docs", href: "/docs" },
  { id: "changelog", label: "Changelog", href: "/changelog" },
];
