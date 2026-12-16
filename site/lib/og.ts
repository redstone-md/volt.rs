// Share cards for every page, drawn by app/og/[slug]/route.tsx and exported as /og/<slug>.png.
import changelog from "@/content/changelog.json";
import docs from "@/content/docs.json";
import { M } from "@/lib/data";
import { FEATURES, SNIPPETS } from "@/lib/features";
import { createCommand, TEMPLATES } from "@/lib/templates";

export type Visual =
  | { kind: "stats"; items: [string, string, string][] }
  | { kind: "bars"; rows: [string, number, number, string, string][] }
  | { kind: "code"; lines: string[] }
  | { kind: "command"; text: string; tags: string[] }
  | { kind: "list"; items: string[] };
export type Card = { section: string; path: string; title: string; lead: string; visual: Visual };

const n = (v: number) => v.toLocaleString("en-US");
const cut = (s: string, max: number) => (s.length > max ? `${s.slice(0, max - 1).replace(/[\s,.;:]+\S*$/, "")}…` : s);


const featureCards: Card[] = FEATURES.map((f) => ({
  section: "Features", path: `/features/${f.slug}/`, title: f.title, lead: f.short, visual: { kind: "code", lines: SNIPPETS[f.slug] ?? [] },
}));

// Card-length versions of the template summaries.
const TAGLINES: Record<string, string> = {
  default: "A Rust loader feeds the page and server actions change it. Forms work with JavaScript off.",
  web: "The same React pages without a Rust server, for static sites and route handlers.",
  blog: "Prerendered posts, share images drawn from JSX and a like counter served by Rust.",
  auth: "Sign-up and sign-in, Argon2 hashing, server-side sessions and admin-only pages.",
  dashboard: "KPI cards, a revenue chart and an orders table filtered through the URL.",
  fullstack: "Email and OAuth sign-in, sessions per device and an admin area, on any database.",
  saas: "Teams with invitations, plans with seat limits, Stripe Checkout and webhooks.",
  store: "Catalog, cart, checkout with payments and stock across several warehouses.",
};

const templateCards: Card[] = TEMPLATES.map((t) => ({
  section: "Templates", path: `/templates/${t.name}/`, title: t.title, lead: TAGLINES[t.name] ?? cut(t.summary, 120),
  visual: { kind: "command", text: createCommand(t.name), tags: t.features.filter((f) => f.length < 40).slice(0, 3) },
}));

type Doc = { slug: string; title: string; description: string; toc: { text: string; depth: number }[] };
const sentence = (s: string) => s.split(/(?<=[.!?])\s/)[0].replace(/:$/, ".");
const docCards: Card[] = (docs.pages as Doc[]).map((p) => ({
  section: "Docs", path: `/docs/${p.slug}/`, title: p.title, lead: cut(sentence(p.description), 140),
  visual: { kind: "list", items: p.toc.filter((t) => t.depth === 2 && t.text.length < 34).slice(0, 5).map((t) => t.text) },
}));

const releases = (changelog as { version: string }[]).map((r) => r.version).filter((v) => v !== "Unreleased");

export const CARDS: Record<string, Card> = {
  home: {
    section: "", path: "/", title: "React on a Rust server",
    lead: "Next.js App Router pages and next/* imports, served by one native binary. No Node.js in production.",
    visual: { kind: "stats", items: [[n(M.dyn[0]), "req/s", "server-rendered"], [String(M.peak[0]), "MB", "peak memory"], [String(M.start[0]), "ms", "cold start"]] },
  },
  features: { section: "Features", path: "/features/", title: "Next.js on the front, Rust behind it", lead: "Rust loaders and actions, Next.js compatibility, static and ISR rendering, share images and one binary to deploy.", visual: { kind: "list", items: FEATURES.map((f) => f.title) } },
  benchmarks: {
    section: "Benchmarks", path: "/benchmarks/", title: "Measured, not promised", lead: `volt.rs ${M.volt} against Next.js ${M.next} on the same app and machine.`,
    visual: { kind: "bars", rows: [
      ["Server-rendered", M.dyn[0], M.dyn[1], `${n(M.dyn[0])} req/s, ${(M.dyn[0] / M.dyn[1]).toFixed(1)}× more`, `${n(M.dyn[1])} req/s`],
      ["Peak memory", M.peak[0], M.peak[1], `${M.peak[0]} MB, ${(M.peak[1] / M.peak[0]).toFixed(1)}× less`, `${M.peak[1]} MB`],
      ["Cold start", M.start[0], M.start[1], `${M.start[0]} ms, ${(M.start[1] / M.start[0]).toFixed(1)}× faster`, `${M.start[1]} ms`],
    ] },
  },
  templates: { section: "Templates", path: "/templates/", title: "Eight apps to start from", lead: "From a todo list to an online store. Each one runs live on its page.", visual: { kind: "list", items: TEMPLATES.map((t) => t.title) } },
  changelog: { section: "Changelog", path: "/changelog/", title: "Every release, and what changed", lead: `From ${releases.at(-1)} to ${releases[0]}, generated from CHANGELOG.md.`, visual: { kind: "list", items: releases } },
  docs: { section: "Docs", path: "/docs/", title: "Documentation", lead: "Routing, Rust loaders and actions, static export, deployment and moving from Next.js.", visual: { kind: "list", items: (docs.pages as Doc[]).slice(0, 7).map((p) => p.title).filter((t) => t.length < 30) } },
  ...Object.fromEntries(featureCards.map((c) => [`feature-${c.path.split("/")[2]}`, c])),
  ...Object.fromEntries(templateCards.map((c) => [`template-${c.path.split("/")[2]}`, c])),
  ...Object.fromEntries(docCards.map((c) => [`doc-${c.path.split("/")[2]}`, c])),
};
