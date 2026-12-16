import type { Metadata } from "volt-rs";

import { CacheSim } from "@/components/features/cache-sim";
import { FeaturePage } from "@/components/features/frame";
import { FEATURES } from "@/lib/features";

const f = FEATURES.find((x) => x.slug === "rendering")!;
export const metadata: Metadata = { title: f.title, description: f.short };

export default function Page() {
  return (
    <FeaturePage slug="rendering">
      <CacheSim />
    </FeaturePage>
  );
}
