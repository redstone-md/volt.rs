import type { Metadata } from "volt-rs";

import SaasDemo from "@/components/demos/saas";
import { TemplatePage } from "@/components/templates/page";
import { TEMPLATES } from "@/lib/templates";
import { ogImage } from "@/lib/og-meta";

const t = TEMPLATES.find((x) => x.name === "saas")!;
export const metadata: Metadata = { title: `${t.title} template`, description: t.summary, ...ogImage("template-saas", t.title) };

export default function Page() {
  return (
    <TemplatePage name="saas">
      <SaasDemo />
    </TemplatePage>
  );
}
