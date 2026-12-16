import type { MetadataRoute } from "volt-rs";

import { posts } from "@/content/posts";

export default function sitemap(): MetadataRoute.Sitemap {
  return [
    { url: "/", changeFrequency: "weekly", priority: 1 },
    { url: "/about" },
    ...posts.map((post) => ({ url: `/blog/${post.slug}`, lastModified: post.date, priority: 0.7 })),
  ];
}
