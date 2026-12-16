export type Feature = { slug: string; title: string; short: string; lead: string; points: string[]; docs: [string, string][] };

/** One page per capability under /features, in menu order. */
export const FEATURES: Feature[] = [
  {
    slug: "rust-backend",
    title: "Rust loaders and actions",
    short: "Write the server in Rust; the TypeScript client is generated from your types.",
    lead: "Pages stay React. Data comes from a `#[loader]` for the route, mutations go through an `#[action]`, and both are typed end to end: change a struct and the compiler names the page that broke.",
    points: ["Loaders run before rendering and pass `data` to the page.", "Actions are called from forms or code through `@volt/api`, with field errors for `useActionState`.", "Guards run checks such as `signed_in` before a loader, action or API route.", "Serde attributes and enums carry over to the generated TypeScript."],
    docs: [["Data: loaders, actions, API routes", "/docs/data"], ["Routing", "/docs/routing"]],
  },
  {
    slug: "nextjs",
    title: "Next.js compatibility",
    short: "App Router and Pages Router files, next/* imports and the metadata API work as they are.",
    lead: "Move an app by moving its server code to Rust. Layouts, segment files, Link, the router hooks, next/font, next/image and metadata keep their Next.js shape.",
    points: ["`next/*` imports resolve to volt's runtime, no Next.js installed.", "App Router and Pages Router can live side by side.", "Experimental React Server Components behind `[build] rsc = true`."],
    docs: [["Coming from Next.js", "/docs/migrating-from-nextjs"], ["Pages Router", "/docs/pages-router"], ["React Server Components", "/docs/server-components"]],
  },
  {
    slug: "rendering",
    title: "Static, ISR and streaming",
    short: "Prerender what you can, refresh it in the background, stream the rest.",
    lead: "volt build renders every page that needs no request. The server keeps them in memory, refreshes pages with revalidate in the background, and streams dynamic pages as they render.",
    points: ["Prerendered pages are answered from memory with precomputed headers.", "`revalidate = N` serves the cached copy and renders a fresh one once it expires.", "`ctx.revalidate_path` and cache tags purge pages from actions.", "`volt export` writes the whole app as files for any static host."],
    docs: [["Static generation and export", "/docs/static-generation"], ["Routing: loading UI and streaming", "/docs/routing"]],
  },
  {
    slug: "seo",
    title: "Metadata and share images",
    short: "The metadata API, sitemaps and Open Graph images drawn from JSX in Rust.",
    lead: "Export metadata or generateMetadata as in Next.js. opengraph-image.tsx returns an ImageResponse that Rust draws in about 10 ms on a thread of its own, so share cards never block rendering.",
    points: ["Head tags render on the server for crawlers and update on navigation.", "Sitemap of every known path, robots.txt and llms.txt from `[seo]` in volt.toml.", "ImageResponse supports flexbox, grid, gradients, images and Tailwind in `tw`."],
    docs: [["Metadata and SEO", "/docs/metadata-seo"], ["Configuration", "/docs/configuration"]],
  },
  {
    slug: "deploy",
    title: "One binary to deploy",
    short: "A native server binary and a build folder. No Node.js in production.",
    lead: "volt build produces a release binary with React rendered on embedded QuickJS, plus a .volt folder of assets and prerendered pages. Copy both to a server, a container, or export to static files.",
    points: ["About 12 MB of binary and 3.5 MB of assets for the default template.", "Graceful shutdown that finishes requests in flight.", "HTTP/1.1 and HTTP/2 behind any reverse proxy.", "Static export for apps without server code."],
    docs: [["Deployment", "/docs/deployment"], ["CLI", "/docs/cli"]],
  },
];

/** A few lines that show each feature, on the features page and its share card. */
export const SNIPPETS: Record<string, string[]> = {
  "rust-backend": ["#[loader(\"/\")]", "async fn home(ctx: Ctx) -> Result<Vec<Todo>>", "", "// app/page.tsx", "export default function Home({ data }: PageProps<\"/\">)"],
  nextjs: ["import Link from \"next/link\";", "import { useRouter } from \"next/navigation\";", "import Image from \"next/image\";", "export const metadata = { title: \"Shop\" };"],
  rendering: ["export const revalidate = 60;", "", "/blog is static: 0.2 ms from memory", "/pricing is ISR: stale copy, fresh one rendering", "/dashboard streams: first byte in 4 ms"],
  seo: ["// app/blog/[slug]/opengraph-image.tsx", "return new ImageResponse(<Card post={post} />);", "", "drawn in Rust in about 10 ms"],
  deploy: ["$ volt build", "target/release/my-app     12 MB", ".volt/                    3.5 MB", "$ scp -r my-app .volt server:/srv/app"],
};
