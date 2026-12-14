import type { PageProps } from "@volt/api";

export const metadata = { title: "Cached static" };
export const revalidate = 3600;
export const dynamic = "force-static";

export default function CachedStaticPage({ data }: PageProps<"/cached-static">) {
  return (
    <main>
      <h1>Cached</h1>
      <p id="renders">{data.renders}</p>
    </main>
  );
}
