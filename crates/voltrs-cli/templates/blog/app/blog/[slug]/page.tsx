import type { Metadata, PageProps } from "volt-rs";
import Link from "volt-rs/link";
import { notFound } from "volt-rs/navigation";

import { LikeButton } from "@/components/like-button";
import { findPost, formatDate, posts } from "@/content/posts";

type PostPageProps = PageProps<undefined, { slug: string }>;

export const dynamicParams = false;

export function generateStaticParams() {
  return posts.map((post) => ({ slug: post.slug }));
}

export function generateMetadata({ params }: PostPageProps): Metadata {
  const post = findPost(params.slug);
  if (!post) return {};
  return {
    title: post.title,
    description: post.summary,
    openGraph: { type: "article", siteName: "{{name}}", publishedTime: post.date },
  };
}

export default function PostPage({ params }: PostPageProps) {
  const post = findPost(params.slug);
  if (!post) notFound();
  return (
    <article className="space-y-6">
      <header className="space-y-2">
        <Link href="/" className="text-sm text-muted-foreground hover:text-foreground">
          ← All posts
        </Link>
        <h1 className="text-3xl font-bold tracking-tight">{post.title}</h1>
        <p className="text-sm text-muted-foreground">
          {formatDate(post.date)} · {post.tags.join(", ")}
        </p>
      </header>
      {post.body.map((paragraph) => (
        <p key={paragraph} className="leading-7">
          {paragraph}
        </p>
      ))}
      <footer className="flex items-center gap-4 border-t pt-6">
        <LikeButton slug={post.slug} />
        <a href={`/blog/${post.slug}/opengraph-image`} className="text-sm text-muted-foreground hover:underline">
          View share image
        </a>
      </footer>
    </article>
  );
}
