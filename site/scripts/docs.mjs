// Turns the Markdown guides in ../docs into content/docs.json for the site.
// Runs in Node before `volt dev` and `volt export`: the pages themselves only
// read the generated JSON, because static generation runs in QuickJS without
// file system access.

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
  const description = (para?.text ?? "").replace(/\[([^\]]+)\]\([^)]+\)/g, "$1").replace(/[`*_]/g, "").replace(/\s+/g, " ").trim().slice(0, 200);
  return { slug, title, description, html, toc, source: `${repo}/blob/main/docs/${slug}.md` };
}

const listed = SECTIONS.flatMap(([, s]) => s);
const missing = (await readdir(docsDir)).filter((f) => f.endsWith(".md")).map((f) => f.slice(0, -3)).filter((s) => !listed.includes(s));
if (missing.length) {
  console.error(`docs not listed in site/scripts/docs.mjs SECTIONS: ${missing.join(", ")}`);
  process.exit(1);
}

const pages = [];
for (const slug of listed) pages.push(await convert(slug));
const sections = SECTIONS.map(([name, slugs]) => ({ name, pages: slugs.map((s) => ({ slug: s, title: pages.find((p) => p.slug === s).title })) }));

await mkdir(join(root, "content"), { recursive: true });
await writeFile(join(root, "content", "docs.json"), JSON.stringify({ sections, pages }));
console.log(`docs: ${pages.length} pages written to content/docs.json`);
