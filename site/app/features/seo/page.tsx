import type { Metadata } from "volt-rs";

import { OgEditor } from "@/components/features/og-editor";
import { FeaturePage } from "@/components/features/frame";
import { FEATURES } from "@/lib/features";
import { ogImage } from "@/lib/og-meta";

const f = FEATURES.find((x) => x.slug === "seo")!;
export const metadata: Metadata = { title: f.title, description: f.short, ...ogImage("feature-seo", f.title) };

export default function Page() {
  return (
    <FeaturePage slug="seo">
      <OgEditor />
    </FeaturePage>
  );
}
