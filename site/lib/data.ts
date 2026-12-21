// Figures for the landing page, from docs/benchmarks.md. Update them with every release.
// Measured 21 Dec 2026: volt.rs 0.0.7 vs Next.js 16.5.3 on Node.js 22.24, 4 vCPU, oha 1.17.
export const M = {
  date: "21 Dec 2026", volt: "0.0.7", next: "16.5.3", node: "22.24",
  dyn: [1304, 328], stat: [38275, 1962], dyn256: [1293, 396],
  p50: [49, 196], p99: [62, 421], sp50: [1.6, 31], p99_256: [242, 4337],
  idle: [20, 95], load: [47, 276], peak: [56, 367], cool: [30, 154],
  start: [51, 494], build: [1.2, 5.7], deploy: [16, 493],
};
const V = [20, 20, 20, 20, 20, 29, 44, 45, 45, 45, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 47, 47, 47, 47, 48, 53, 55, 55, 55, 56, 56, 56, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 31, 31, 31, 31, 31, 31];
const N = [96, 96, 96, 96, 96, 98, 150, 193, 234, 255, 255, 260, 269, 269, 269, 270, 268, 267, 269, 268, 263, 274, 276, 276, 276, 276, 276, 277, 277, 276, 269, 276, 282, 294, 296, 325, 329, 331, 335, 342, 342, 354, 364, 356, 357, 320, 320, 320, 320, 320, 320, 320, 320, 320, 320, 320, 320, 320, 320, 320, 320, 320, 320, 320, 320, 162, 152, 152, 152, 152, 152, 152, 152, 152, 152, 152, 152, 152, 152, 152, 152];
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
