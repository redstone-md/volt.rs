import type { Metadata } from "volt-rs";

import AuthDemo from "@/components/demos/auth";
import { TemplatePage } from "@/components/templates/page";
import { TEMPLATES } from "@/lib/templates";

const t = TEMPLATES.find((x) => x.name === "auth")!;
export const metadata: Metadata = { title: `${t.title} template`, description: t.summary };

export default function Page() {
  return (
    <TemplatePage name="auth">
      <AuthDemo />
    </TemplatePage>
  );
}
