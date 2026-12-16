import Link from "volt-rs/link";

import { formatDate, sortedPosts } from "@/content/posts";

export const metadata = { title: { absolute: "{{name}}" } };

export default function Home() {
  return (
    <div className="space-y-10">
      <section className="space-y-2">
        <h1 className="text-3xl font-bold tracking-tight">Notes from a Rust-powered React app</h1>
        <p className="text-muted-foreground">
          Every page here is prerendered HTML. Share a post link to see its generated preview card.
        </p>
      </section>
      <ul className="space-y-8">
        {sortedPosts.map((post) => (
          <li key={post.slug} className="space-y-1">
            <p className="text-xs text-muted-foreground">
              {formatDate(post.date)} · {post.tags.join(", ")}
            </p>
            <Link href={`/blog/${post.slug}`} className="text-xl font-semibold hover:underline">
              {post.title}
            </Link>
            <p className="text-muted-foreground">{post.summary}</p>
          </li>
        ))}
      </ul>
    </div>
  );
}
