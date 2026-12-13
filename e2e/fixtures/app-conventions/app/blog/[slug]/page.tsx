import type { PageProps } from "volt-rs";
import { forbidden, notFound, unauthorized } from "next/navigation";

export function generateMetadata({ params }: PageProps<undefined, { slug: string }>) {
  return { title: params.slug };
}

export default function Post({ params }: PageProps<undefined, { slug: string }>) {
  if (params.slug === "missing") notFound();
  if (params.slug === "members") forbidden();
  if (params.slug === "drafts") unauthorized();
  return <h1 id="post">Post {params.slug}</h1>;
}
