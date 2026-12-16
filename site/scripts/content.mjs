// Turns the Markdown guides in ../docs into content/docs.json for the site.
// Runs in Node before `volt dev` and `volt export`: the pages themselves only
// read the generated JSON, because static generation runs in QuickJS without
// file system access.

import { execFileSync } from "node:child_process";
import { mkdir, readdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import GithubSlugger from "github-slugger";
import { Marked } from "marked";
import { createHighlighter } from "shiki";

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const docsDir = join(root, "..", "docs");
const repo = "https://github.com/redstone-md/volt.rs";

/** Sidebar order. Every file in docs/ has to be listed here. */
export const SECTIONS = [
  ["Start", ["getting-started", "migrating-from-nextjs", "cli"]],
  ["Guides", ["routing", "data", "server-components", "pages-router", "metadata-seo", "styling", "i18n", "store"]],
  ["Ship", ["static-generation", "deployment", "configuration"]],
  ["Internals", ["architecture", "benchmarks"]],
];

const toml = await readFile(join(root, "volt.toml"), "utf8");
const basePath = toml.match(/^base_path\s*=\s*"([^"]*)"/m)?.[1] ?? "";
const trailing = /^trailing_slash\s*=\s*true/m.test(toml);
const docHref = (slug, hash = "") => `${basePath}/docs/${slug}${trailing ? "/" : ""}${hash}`;

const langs = ["rust", "tsx", "ts", "js", "jsx", "json", "toml", "bash", "sh", "css", "scss", "html", "ini", "dockerfile", "text", "diff", "yaml", "mdx"];
const shiki = await createHighlighter({ themes: ["vitesse-dark"], langs });

function rewriteHref(href) {
  if (/^[a-z]+:/i.test(href) || href.startsWith("#")) return href;
  const m = href.match(/^(?:\.\/)?([a-z0-9-]+)\.md(#.*)?$/i);
  if (m) return docHref(m[1], m[2] ?? "");
  // Files outside docs/ (README, crates, templates) live on GitHub.
  return `${repo}/blob/main/${href.replace(/^(\.\.\/)+/, "")}`;
}

async function convert(slug) {
  const md = await readFile(join(docsDir, `${slug}.md`), "utf8");
  const slugger = new GithubSlugger();
  const toc = [];
  let title = slug;
  const marked = new Marked({
    gfm: true,
    renderer: {
      heading({ tokens, depth, text }) {
        const html = this.parser.parseInline(tokens);
        const plain = html.replace(/<[^>]+>/g, "").replace(/&amp;/g, "&").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, '"').replace(/&#39;/g, "'");
        if (depth === 1) {
          title = plain;
          return "";
        }
        const id = slugger.slug(text);
        if (depth <= 3) toc.push({ id, text: plain, depth });
        return `<h${depth} id="${id}"><a class="anchor" href="#${id}" aria-hidden="true">#</a>${html}</h${depth}>\n`;
      },
      code({ text, lang }) {
        const l = (lang || "text").split(/\s/)[0].toLowerCase();
        const use = langs.includes(l) ? l : "text";
        return `<div class="code">${shiki.codeToHtml(text, { lang: use, theme: "vitesse-dark" })}</div>\n`;
      },
      link({ href, title: t, tokens }) {
        const out = rewriteHref(href);
        const ext = /^https?:/.test(out) ? ' target="_blank" rel="noreferrer"' : "";
        return `<a href="${out}"${t ? ` title="${t}"` : ""}${ext}>${this.parser.parseInline(tokens)}</a>`;
      },
      table(token) {
        const head = token.header.map((c) => `<th${c.align ? ` align="${c.align}"` : ""}>${this.parser.parseInline(c.tokens)}</th>`).join("");
        const body = token.rows.map((r) => `<tr>${r.map((c) => `<td${c.align ? ` align="${c.align}"` : ""}>${this.parser.parseInline(c.tokens)}</td>`).join("")}</tr>`).join("");
        return `<div class="table"><table><thead><tr>${head}</tr></thead><tbody>${body}</tbody></table></div>\n`;
      },
    },
  });
  const html = await marked.parse(md);
  const para = marked.lexer(md).find((t) => t.type === "paragraph");
  const description = (para?.text ?? "").replace(/\[([^\]]+)\]\([^)]+\)/g, "$1").replace(/[`*_]/g, "").replace(/\s+/g, " ").trim().replace(/:$/, ".").slice(0, 200);
  return { slug, title, description, html, toc, source: `${repo}/blob/main/docs/${slug}.md` };
}

const listed = SECTIONS.flatMap(([, s]) => s);
const missing = (await readdir(docsDir)).filter((f) => f.endsWith(".md")).map((f) => f.slice(0, -3)).filter((s) => !listed.includes(s));
if (missing.length) {
  console.error(`docs not listed in site/scripts/content.mjs SECTIONS: ${missing.join(", ")}`);
  process.exit(1);
}

const pages = [];
for (const slug of listed) pages.push(await convert(slug));
const sections = SECTIONS.map(([name, slugs]) => ({ name, pages: slugs.map((s) => ({ slug: s, title: pages.find((p) => p.slug === s).title })) }));

await mkdir(join(root, "content"), { recursive: true });
await writeFile(join(root, "content", "docs.json"), JSON.stringify({ sections, pages }));
console.log(`docs: ${pages.length} pages written to content/docs.json`);

const plain = new Marked({ gfm: true });

// Changelog: one entry per `## <version>` section of CHANGELOG.md.
const changelogMd = await readFile(join(root, "..", "CHANGELOG.md"), "utf8");
const releases = [];
// The release date is the tag's commit date; CI checks out with full history so the tags are there.
function tagDate(version) {
  try {
    return execFileSync("git", ["log", "-1", "--format=%cs", `v${version}`], { cwd: root, stdio: ["ignore", "pipe", "ignore"] }).toString().trim() || null;
  } catch {
    return null;
  }
}
for (const part of changelogMd.split(/^## /m).slice(1)) {
  const [heading, ...rest] = part.split("\n");
  const items = plain.lexer(rest.join("\n")).filter((t) => t.type === "list").flatMap((l) => l.items.map((i) => plain.parseInline(i.text)));
  const version = heading.trim();
  releases.push({ version, date: tagDate(version), items });
}
await writeFile(join(root, "content", "changelog.json"), JSON.stringify(releases));
console.log(`changelog: ${releases.length} releases written to content/changelog.json`);

// Templates: template.json and the feature table of each template's README.
const templatesDir = join(root, "..", "crates", "voltrs-cli", "templates");
const templates = {};
const skip = /^(AGENTS\.md|README\.md|_gitignore|components\.json|tsconfig\.json|template\.json|node_modules)$/;
async function filesOf(dir, prefix = "") {
  const out = [];
  for (const e of (await readdir(dir, { withFileTypes: true })).sort((a, b) => Number(b.isDirectory()) - Number(a.isDirectory()) || a.name.localeCompare(b.name))) {
    if (skip.test(e.name)) continue;
    if (e.isDirectory()) out.push(`${prefix}${e.name}/`, ...(await filesOf(join(dir, e.name), `${prefix}  `)));
    else out.push(`${prefix}${e.name}`);
  }
  return out;
}
for (const name of (await readdir(templatesDir)).sort()) {
  const readme = await readFile(join(templatesDir, name, "README.md"), "utf8").catch(() => "");
  const meta = JSON.parse(await readFile(join(templatesDir, name, "template.json"), "utf8").catch(() => "{}"));
  const tables = plain.lexer(readme).filter((t) => t.type === "table");
  const table = tables.find((t) => /feature/i.test(t.header[0]?.text ?? ""));
  const env = tables.find((t) => /variable/i.test(t.header[0]?.text ?? ""));
  const tokens = plain.lexer(readme);
  const at = tokens.findIndex((t) => t.type === "heading" && /structure/i.test(t.text));
  const tree = at >= 0 ? tokens.slice(at).find((t) => t.type === "code")?.text : null;
  templates[name] = {
    extends: meta.extends ?? null,
    options: meta.options ?? {},
    tags: meta.tags ?? [],
    features: (table?.rows ?? []).map((r) => ({ feature: plain.parseInline(r[0].text), where: plain.parseInline(r[1].text) })),
    env: env ? { head: env.header.map((c) => c.text), rows: env.rows.map((r) => r.map((c) => plain.parseInline(c.text))) } : null,
    tree: tree ?? (await filesOf(join(templatesDir, name))).join("\n"),
  };
}
await writeFile(join(root, "content", "templates.json"), JSON.stringify(templates));
console.log(`templates: ${Object.keys(templates).length} written to content/templates.json`);

// Next.js compatibility: the tables and the "Not supported yet" list of docs/migrating-from-nextjs.md.
const migrating = plain.lexer(await readFile(join(docsDir, "migrating-from-nextjs.md"), "utf8"));
const compat = [];
let heading = "";
for (const t of migrating) {
  if (t.type === "heading" && t.depth === 2) heading = t.text;
  const status = /unchanged/i.test(heading) ? "same" : /changes/i.test(heading) ? "changed" : /not supported/i.test(heading) ? "missing" : null;
  if (!status) continue;
  const link = (html) => html.replace(/href="(?:\.\/)?([a-z0-9-]+)\.md(#[^"]*)?"/g, (_m, slug, hash = "") => `href="${docHref(slug, hash)}"`);
  if (t.type === "table") for (const r of t.rows) compat.push({ status, next: link(plain.parseInline(r[0].text)), volt: link(plain.parseInline(r[1].text)) });
  if (t.type === "list") for (const i of t.items) compat.push({ status, next: link(plain.parseInline(i.text)), volt: "" });
}
await writeFile(join(root, "content", "compat.json"), JSON.stringify(compat));
console.log(`compat: ${compat.length} rows written to content/compat.json`);

// Share cards: one prerendered route handler per card in lib/og.ts, exported as /og/<key>.png.
const featureSlugs = [...(await readFile(join(root, "lib", "features.ts"), "utf8")).matchAll(/slug: "([a-z0-9-]+)"/g)].map((m) => m[1]);
const cards = ["home", "features", "benchmarks", "templates", "changelog", "docs",
  ...featureSlugs.map((s) => `feature-${s}`), ...Object.keys(templates).map((n) => `template-${n}`), ...pages.map((p) => `doc-${p.slug}`)];
for (const key of cards) {
  const dir = join(root, "app", "og", `${key}.png`);
  await mkdir(dir, { recursive: true });
  await writeFile(join(dir, "route.tsx"), `// Generated by scripts/content.mjs.\nimport { card } from "@/components/og/route";\n\nexport const dynamic = "force-static";\nexport const GET = card("${key}");\n`);
}
console.log(`og: ${cards.length} share cards routed under app/og/`);
