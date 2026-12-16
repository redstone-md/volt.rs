import type { Metadata } from "volt-rs";

import AuthDemo from "@/components/demos/auth";
import { TemplatePage } from "@/components/templates/page";
import { TEMPLATES } from "@/lib/templates";
import { ogImage } from "@/lib/og-meta";

const t = TEMPLATES.find((x) => x.name === "auth")!;
export const metadata: Metadata = { title: `${t.title} template`, description: t.summary, ...ogImage("template-auth", t.title) };

export default function Page() {
  return (
    <TemplatePage name="auth">
      <AuthDemo />
    </TemplatePage>
  );
}
