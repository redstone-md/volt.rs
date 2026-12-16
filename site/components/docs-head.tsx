import Head from "next/head";

import { SITE } from "@/lib/nav";

/** Head tags of the Pages Router docs, which do not get the App Router layout metadata. */
export function DocsHead({ title, description, card, path }: { title: string; description: string; card: string; path: string }) {
  const image = `${SITE}/og/${card}.png`;
  return (
    <Head>
      <title>{title}</title>
      <meta name="description" content={description} />
      <meta name="theme-color" content="#07070a" />
      <link rel="icon" href="/favicon.svg" type="image/svg+xml" />
      <link rel="canonical" href={`${SITE}${path}`} />
      <meta property="og:type" content="article" />
      <meta property="og:site_name" content="volt.rs" />
      <meta property="og:title" content={title} />
      <meta property="og:description" content={description} />
      <meta property="og:url" content={`${SITE}${path}`} />
      <meta property="og:image" content={image} />
      <meta property="og:image:width" content="1200" />
      <meta property="og:image:height" content="630" />
      <meta name="twitter:card" content="summary_large_image" />
      <meta name="twitter:image" content={image} />
    </Head>
  );
}
