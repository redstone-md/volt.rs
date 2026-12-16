import { ImageResponse } from "volt-rs/og";

import { ShareCard } from "@/components/share-card";
import { findPost, formatDate } from "@/content/posts";

export const alt = "Post cover";
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export default async function Image({ params }: { params: Promise<{ slug: string }> }) {
  const { slug } = await params;
  const post = findPost(slug);
  return new ImageResponse(
    <ShareCard
      eyebrow={post?.tags.join(" · ") ?? "Blog"}
      title={post?.title ?? "Not found"}
      footer={post ? formatDate(post.date) : "{{name}}"}
    />,
    size,
  );
}
