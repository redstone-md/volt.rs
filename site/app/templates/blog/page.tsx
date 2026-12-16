import type { Metadata } from "volt-rs";

import BlogDemo from "@/components/demos/blog";
import { TemplatePage } from "@/components/templates/page";
import { TEMPLATES } from "@/lib/templates";

const t = TEMPLATES.find((x) => x.name === "blog")!;
export const metadata: Metadata = { title: `${t.title} template`, description: t.summary };

export default function Page() {
  return (
    <TemplatePage name="blog">
      <BlogDemo />
    </TemplatePage>
  );
}
