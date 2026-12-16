import type { Metadata } from "volt-rs";

import DashboardDemo from "@/components/demos/dashboard";
import { TemplatePage } from "@/components/templates/page";
import { TEMPLATES } from "@/lib/templates";
import { ogImage } from "@/lib/og-meta";

const t = TEMPLATES.find((x) => x.name === "dashboard")!;
export const metadata: Metadata = { title: `${t.title} template`, description: t.summary, ...ogImage("template-dashboard", t.title) };

export default function Page() {
  return (
    <TemplatePage name="dashboard">
      <DashboardDemo />
    </TemplatePage>
  );
}
