import type { Metadata } from "volt-rs";

import { WebDemo } from "@/components/demos/todo";
import { TemplatePage } from "@/components/templates/page";
import { TEMPLATES } from "@/lib/templates";
import { ogImage } from "@/lib/og-meta";

const t = TEMPLATES.find((x) => x.name === "web")!;
export const metadata: Metadata = { title: `${t.title} template`, description: t.summary, ...ogImage("template-web", t.title) };

export default function Page() {
  return (
    <TemplatePage name="web">
      <WebDemo />
    </TemplatePage>
  );
}
