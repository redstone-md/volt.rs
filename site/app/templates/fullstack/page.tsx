import type { Metadata } from "volt-rs";

import FullstackDemo from "@/components/demos/fullstack";
import { TemplatePage } from "@/components/templates/page";
import { TEMPLATES } from "@/lib/templates";
import { ogImage } from "@/lib/og-meta";

const t = TEMPLATES.find((x) => x.name === "fullstack")!;
export const metadata: Metadata = { title: `${t.title} template`, description: t.summary, ...ogImage("template-fullstack", t.title) };

export default function Page() {
  return (
    <TemplatePage name="fullstack">
      <FullstackDemo />
    </TemplatePage>
  );
}
