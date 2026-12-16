// Figures for the landing page, from docs/benchmarks.md. Update them with every release.
// Measured 15 Dec 2026: volt.rs 0.0.6 vs Next.js 16.5.2 on Node.js 22.23, 4 vCPU, oha 1.17.
export const M = {
  date: "15 Dec 2026", volt: "0.0.6", next: "16.5.2", node: "22.23",
  dyn: [1189, 331], stat: [34755, 1877], dyn256: [1178, 397],
  p50: [53, 190], p99: [64, 397], sp50: [1.8, 32], p99_256: [255, 1992],
  idle: [19, 84], load: [45, 269], peak: [56, 318], cool: [30, 131],
  start: [59, 612], build: [1.3, 5.6], deploy: [16, 493],
};
const V = [19, 19, 19, 19, 19, 42, 43, 43, 43, 43, 44, 44, 44, 44, 44, 44, 44, 44, 44, 44, 45, 45, 45, 45, 45, 45, 45, 45, 45, 45, 48, 53, 53, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 54, 42, 29, 29, 29, 29, 29];
const N = [84, 84, 84, 84, 84, 133, 166, 207, 239, 241, 240, 258, 258, 259, 262, 264, 263, 262, 262, 261, 260, 263, 265, 265, 264, 265, 266, 266, 268, 267, 265, 271, 275, 284, 291, 294, 327, 331, 332, 340, 349, 348, 349, 350, 350, 309, 309, 309, 309, 309, 309, 309, 309, 309, 309, 309, 309, 309, 309, 309, 309, 309, 309, 309, 309, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144];
export const TRACE = V.map((v, i) => ({ t: i, volt: v, next: N[i] }));
export const DOCS = [
  ["Getting started", "getting-started", "First app in two commands"],
  ["Routing", "routing", "Layouts, segments, parallel routes"],
  ["Loaders and actions", "data", "Typed Rust data layer"],
  ["Metadata and SEO", "metadata-seo", "Open Graph, sitemap, robots"],
  ["Styling and assets", "styling", "Tailwind, Sass, fonts, images"],
  ["Static generation", "static-generation", "ISR, cache tags, export"],
  ["Deployment", "deployment", "One binary to a server"],
  ["Coming from Next.js", "migrating-from-nextjs", "What maps one to one"],
  ["Benchmarks", "benchmarks", "Method and every release"],
] as const;
export const IMPORTS = ["next/link", "next/navigation", "next/router", "next/image", "next/font/google", "next/font/local", "next/script", "next/head", "next/form", "next/dynamic", "next/cache", "next/server", "next/headers", "next/og", "next/web-vitals"];
