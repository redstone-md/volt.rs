/** A blog post. Posts are plain data bundled with the app, so pages using them are prerendered. */
export interface Post {
  slug: string;
  title: string;
  summary: string;
  /** ISO date, `YYYY-MM-DD`. */
  date: string;
  tags: string[];
  body: string[];
}

export const posts: Post[] = [
  {
    slug: "hello-volt",
    title: "Hello, volt.rs",
    summary: "React pages rendered by a Rust server, shipped as one native binary.",
    date: "2026-12-01",
    tags: ["intro"],
    body: [
      "This blog is a volt.rs app. Pages are React components in app/, rendered to HTML inside the Rust process and hydrated in the browser.",
      "Every post page is prerendered by volt build, because it has no Rust loader and generateStaticParams lists every slug.",
    ],
  },
  {
    slug: "share-images",
    title: "Share images without a design tool",
    summary: "opengraph-image.tsx draws each card from JSX in about 10 ms.",
    date: "2026-12-08",
    tags: ["seo", "og"],
    body: [
      "Each post has an opengraph-image.tsx next to its page. It returns an ImageResponse, and volt links the image from the page head with its size and alt text.",
      "The drawing runs in Rust on a thread of its own, so it never blocks page rendering.",
    ],
  },
  {
    slug: "likes-in-rust",
    title: "Dynamic bits on a static page",
    summary: "The page is static HTML; the like counter is a Rust action.",
    date: "2026-12-15",
    tags: ["rust", "actions"],
    body: [
      "The like button calls a Rust action through the typed client in @volt/api, and reads the current count from a Rust API route.",
      "The page itself stays prerendered: only the counter talks to the server.",
    ],
  },
];

/** Posts, newest first. */
export const sortedPosts = [...posts].sort((a, b) => b.date.localeCompare(a.date));

export function findPost(slug: string): Post | undefined {
  return posts.find((post) => post.slug === slug);
}

export function formatDate(date: string): string {
  return new Date(`${date}T00:00:00Z`).toLocaleDateString("en-US", { dateStyle: "long", timeZone: "UTC" });
}
