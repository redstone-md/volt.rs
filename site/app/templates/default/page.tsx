import type { Metadata } from "volt-rs";

import TodoDemo from "@/components/demos/todo";
import { TemplatePage } from "@/components/templates/page";
import { TEMPLATES } from "@/lib/templates";

const t = TEMPLATES.find((x) => x.name === "default")!;
export const metadata: Metadata = { title: `${t.title} template`, description: t.summary };

export default function Page() {
  return (
    <TemplatePage name="default">
      <TodoDemo />
    </TemplatePage>
  );
}
