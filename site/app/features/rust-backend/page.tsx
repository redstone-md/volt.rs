import type { Metadata } from "volt-rs";

import { TypeBridge } from "@/components/features/type-bridge";
import { FeaturePage } from "@/components/features/frame";
import { FEATURES } from "@/lib/features";

const f = FEATURES.find((x) => x.slug === "rust-backend")!;
export const metadata: Metadata = { title: f.title, description: f.short };

export default function Page() {
  return (
    <FeaturePage slug="rust-backend">
      <TypeBridge />
    </FeaturePage>
  );
}
