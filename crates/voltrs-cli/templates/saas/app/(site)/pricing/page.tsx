import type { PageProps } from "@volt/api";

import { PricingTable } from "@/components/billing/pricing-table";

export const metadata = { title: "Pricing", description: "Plans for every team size." };

export default function PricingPage({ data }: PageProps<"/pricing">) {
  return (
    <section className="mx-auto max-w-6xl px-6 py-24">
      <div className="mx-auto mb-12 max-w-2xl text-center">
        <h1 className="text-4xl font-semibold tracking-tight">Simple, per-team pricing</h1>
        <p className="mt-3 text-muted-foreground">
          Start free with three seats. Upgrade a team when it grows; cancel any time from the billing portal.
        </p>
      </div>
      <PricingTable plans={data.plans} signedIn={data.signedIn} />
    </section>
  );
}
