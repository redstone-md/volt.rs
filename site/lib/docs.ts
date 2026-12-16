// Read only from getStaticProps and getStaticPaths, so the JSON stays out of browser chunks.
import docs from "@/content/docs.json";

export type TocEntry = { id: string; text: string; depth: number };
export type DocPage = { slug: string; title: string; description: string; html: string; toc: TocEntry[]; source: string };
export type Section = { name: string; pages: { slug: string; title: string }[] };

export const sections = docs.sections as Section[];
export const pages = docs.pages as DocPage[];
