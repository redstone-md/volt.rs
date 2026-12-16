import type { Metadata } from "volt-rs";

export const metadata: Metadata = {
  title: "About",
  description: "How this blog is built.",
};

export default function About() {
  return (
    <article className="space-y-4">
      <h1 className="text-3xl font-bold tracking-tight">About</h1>
      <p className="text-muted-foreground">
        Posts live in <code>content/posts.ts</code>. <code>volt build</code> prerenders every page, draws the share
        images on request with <code>ImageResponse</code> and writes <code>/feed.xml</code> once. The like counter
        is the only part that talks to the Rust server in <code>server/main.rs</code>.
      </p>
    </article>
  );
}
