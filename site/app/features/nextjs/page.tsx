import type { Metadata } from "volt-rs";

import { Compat } from "@/components/features/compat";
import { FeaturePage } from "@/components/features/frame";
import { FEATURES } from "@/lib/features";
import { ogImage } from "@/lib/og-meta";

const f = FEATURES.find((x) => x.slug === "nextjs")!;
export const metadata: Metadata = { title: f.title, description: f.short, ...ogImage("feature-nextjs", f.title) };

export default function Page() {
  return (
    <FeaturePage slug="nextjs">
      <Compat />
    </FeaturePage>
  );
}
