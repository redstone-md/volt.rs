import type { Metadata } from "volt-rs";

import { DeployExplorer } from "@/components/features/deploy";
import { FeaturePage } from "@/components/features/frame";
import { FEATURES } from "@/lib/features";

const f = FEATURES.find((x) => x.slug === "deploy")!;
export const metadata: Metadata = { title: f.title, description: f.short };

export default function Page() {
  return (
    <FeaturePage slug="deploy">
      <DeployExplorer />
    </FeaturePage>
  );
}
