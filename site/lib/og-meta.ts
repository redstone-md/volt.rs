// Kept apart from lib/og.ts so that pages do not bundle the card data.

/** The page a share card belongs to, from its key: `feature-seo` is /features/seo/. */
function pathOf(key: string) {
  if (key === "home") return "/";
  const [kind, ...rest] = key.split("-");
  const section = { feature: "features", template: "templates" }[kind];
  return section ? `/${section}/${rest.join("-")}/` : `/${key}/`;
}

/** Canonical URL, `openGraph` and `twitter` metadata for the share card `/og/<key>.png`. */
export function ogImage(key: string, alt: string) {
  const url = `/og/${key}.png`;
  const path = pathOf(key);
  return {
    alternates: { canonical: path },
    openGraph: { type: "website" as const, siteName: "volt.rs", url: path, images: [{ url, width: 1200, height: 630, alt }] },
    twitter: { card: "summary_large_image" as const, images: [url] },
  };
}
