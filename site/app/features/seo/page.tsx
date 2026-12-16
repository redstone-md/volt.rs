import type { Metadata } from "volt-rs";

import { OgEditor } from "@/components/features/og-editor";
import { FeaturePage } from "@/components/features/frame";
import { FEATURES } from "@/lib/features";

const f = FEATURES.find((x) => x.slug === "seo")!;
export const metadata: Metadata = { title: f.title, description: f.short };

export default function Page() {
  return (
    <FeaturePage slug="seo">
      <OgEditor />
    </FeaturePage>
  );
}
