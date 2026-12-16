"use client";

import { type ReactNode, useState } from "react";

import { DemoFrame, DLink, type ServerEvent, useDemo } from "@/components/demo/kit";
import { OgCard } from "@/components/demo/og-card";

type Post = { slug: string; title: string; summary: string; date: string; tags: string[]; body: string[] };
const POSTS: Post[] = [
  { slug: "likes-in-rust", title: "Dynamic bits on a static page", summary: "The page is static HTML; the like counter is a Rust action.", date: "December 15, 2026", tags: ["rust", "actions"], body: ["The like button calls a Rust action through the typed client in @volt/api, and reads the current count from a Rust API route.", "The page itself stays prerendered: only the counter talks to the server."] },
  { slug: "share-images", title: "Share images without a design tool", summary: "opengraph-image.tsx draws each card from JSX in about 10 ms.", date: "December 8, 2026", tags: ["seo", "og"], body: ["Each post has an opengraph-image.tsx next to its page. It returns an ImageResponse, and volt links the image from the page head with its size and alt text.", "The drawing runs in Rust on a thread of its own, so it never blocks page rendering."] },
  { slug: "hello-volt", title: "Hello, volt.rs", summary: "React pages rendered by a Rust server, shipped as one native binary.", date: "December 1, 2026", tags: ["intro"], body: ["This blog is a volt.rs app. Pages are React components in app/, rendered to HTML inside the Rust process and hydrated in the browser.", "Every post page is prerendered by volt build, because it has no Rust loader and generateStaticParams lists every slug."] },
];

function Shell({ children }: { children: ReactNode }) {
  return (
    <>
      <header className="border-b border-zinc-200">
        <nav className="mx-auto flex h-14 max-w-3xl items-center gap-6 px-6 text-sm">
          <DLink to="/" className="font-semibold">⚡ blog</DLink>
          <DLink to="/about" className="text-zinc-500 hover:text-zinc-900">About</DLink>
          <DLink to="/feed.xml" className="ml-auto text-zinc-500 hover:text-zinc-900">RSS</DLink>
        </nav>
      </header>
      <main className="mx-auto max-w-3xl px-6 py-10">{children}</main>
    </>
  );
}

function Likes({ slug, likes, setLikes }: { slug: string; likes: Record<string, number>; setLikes: (l: Record<string, number>) => void }) {
  const { log } = useDemo();
  const [liked, setLiked] = useState(false);
  const n = likes[slug] ?? 0;
  return (
    <button
      type="button"
      disabled={liked}
      onClick={() => {
        setLiked(true);
        setLikes({ ...likes, [slug]: n + 1 });
        log({ kind: "action", name: "like_post", detail: `{ slug: "${slug}" } → ${n + 1}`, file: "server/main.rs" });
      }}
      className="inline-flex h-8 items-center gap-2 rounded-md border border-zinc-200 px-3 text-sm hover:bg-zinc-50 disabled:opacity-100"
      aria-pressed={liked}
    >
      <span className={liked ? "text-red-500" : ""}>{liked ? "♥" : "♡"}</span>
      <span className="tabular-nums">{n}</span>
    </button>
  );
}

function Page({ path, likes, setLikes }: { path: string; likes: Record<string, number>; setLikes: (l: Record<string, number>) => void }) {
  if (path === "/feed.xml") {
    return (
      <pre className="p-6 font-mono text-xs leading-relaxed text-zinc-700">{`<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0">
  <channel>
    <title>blog</title>
    <link>http://localhost:3000</link>
${POSTS.map((p) => `    <item>
      <title>${p.title}</title>
      <link>http://localhost:3000/blog/${p.slug}</link>
      <description>${p.summary}</description>
    </item>`).join("\n")}
  </channel>
</rss>`}</pre>
    );
  }
  const og = path.match(/^\/blog\/([^/]+)\/opengraph-image$/);
  if (og) {
    const p = POSTS.find((x) => x.slug === og[1])!;
    return (
      <div className="grid min-h-[560px] place-items-center bg-zinc-800 p-6">
        <div className="w-full max-w-2xl"><OgCard eyebrow={p.tags.join(" · ")} title={p.title} footer={p.date} /></div>
      </div>
    );
  }
  const post = POSTS.find((x) => path === `/blog/${x.slug}`);
  if (post) {
    return (
      <Shell>
        <DLink to="/" className="text-sm text-zinc-500 hover:text-zinc-900">← All posts</DLink>
        <h1 className="mt-2 text-3xl font-bold tracking-tight">{post.title}</h1>
        <p className="mt-1 text-sm text-zinc-500">{post.date} · {post.tags.join(", ")}</p>
        <div className="mt-6 space-y-4 leading-7">{post.body.map((b) => <p key={b}>{b}</p>)}</div>
        <div className="mt-8 flex items-center gap-4 border-t border-zinc-200 pt-6">
          <Likes slug={post.slug} likes={likes} setLikes={setLikes} />
          <DLink to={`/blog/${post.slug}/opengraph-image`} className="text-sm text-zinc-500 hover:text-zinc-900">View share image</DLink>
        </div>
      </Shell>
    );
  }
  if (path === "/about") {
    return (
      <Shell>
        <h1 className="text-3xl font-bold tracking-tight">About</h1>
        <p className="mt-2 text-zinc-500">Posts are typed data in content/posts.ts. Change one and volt build prerenders it again, with a new share image.</p>
      </Shell>
    );
  }
  return (
    <Shell>
      <h1 className="text-3xl font-bold tracking-tight">Notes from a Rust-powered React app</h1>
      <p className="mt-2 text-zinc-500">Every page here is prerendered HTML. Open a post and press the heart: that part is Rust.</p>
      <ul className="mt-10 space-y-8">
        {POSTS.map((p) => (
          <li key={p.slug}>
            <p className="text-xs text-zinc-500">{p.date} · {p.tags.join(", ")}</p>
            <DLink to={`/blog/${p.slug}`} className="mt-1 block text-xl font-semibold hover:underline">{p.title}</DLink>
            <p className="text-zinc-500">{p.summary}</p>
          </li>
        ))}
      </ul>
    </Shell>
  );
}

function enter(path: string): ServerEvent[] {
  if (path.endsWith("/opengraph-image")) return [{ kind: "api", name: "opengraph-image.tsx", detail: "ImageResponse drawn by takumi in ~10 ms, then cached", file: "app/blog/[slug]/opengraph-image.tsx" }];
  if (path === "/feed.xml") return [{ kind: "cache", name: "/feed.xml", detail: 'route handler with dynamic = "force-static", built once', file: "app/feed.xml/route.ts" }];
  const post = path.startsWith("/blog/") ? path.slice(6) : null;
  return [
    { kind: "cache", name: path, detail: post ? "prerendered from generateStaticParams" : "prerendered page from memory" },
    ...(post ? [{ kind: "api" as const, name: `GET /api/likes/${post}`, detail: "current count for the button", file: "server/main.rs" }] : []),
  ];
}

/** The `blog` template: prerendered posts, share images and likes in Rust. */
export default function BlogDemo() {
  const [likes, setLikes] = useState<Record<string, number>>({ "likes-in-rust": 12, "share-images": 7, "hello-volt": 31 });
  return <DemoFrame app="blog" start="/" onNavigate={enter} render={(p) => <Page path={p} likes={likes} setLikes={setLikes} />} />;
}
