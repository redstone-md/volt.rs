import type { Metadata } from "volt-rs";

import StoreDemo from "@/components/demos/store";
import { TemplatePage } from "@/components/templates/page";
import { TEMPLATES } from "@/lib/templates";
import { ogImage } from "@/lib/og-meta";

const t = TEMPLATES.find((x) => x.name === "store")!;
export const metadata: Metadata = { title: `${t.title} template`, description: t.summary, ...ogImage("template-store", t.title) };

export default function Page() {
  return (
    <TemplatePage name="store">
      <StoreDemo />
    </TemplatePage>
  );
}
