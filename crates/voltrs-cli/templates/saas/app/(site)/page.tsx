import type { PageProps } from "@volt/api";

import { PricingTable } from "@/components/billing/pricing-table";
import { CallToAction } from "@/components/landing/call-to-action";
import { Faq } from "@/components/landing/faq";
import { Features } from "@/components/landing/features";
import { Hero } from "@/components/landing/hero";
import { StackLoop } from "@/components/landing/stack-loop";
import { Stats } from "@/components/landing/stats";
import { Testimonials } from "@/components/landing/testimonials";

export default function Home({ data }: PageProps<"/">) {
  return (
    <>
      <Hero />
      <StackLoop />
      <Features />
      <Stats />
      <section id="pricing" className="mx-auto max-w-6xl scroll-mt-20 px-6 py-16">
        <div className="mx-auto mb-10 max-w-2xl text-center">
          <h2 className="text-3xl font-semibold tracking-tight">Pricing</h2>
          <p className="mt-2 text-muted-foreground">Free for small teams. Pay per team when it grows.</p>
        </div>
        <PricingTable plans={data.plans} signedIn={data.signedIn} />
      </section>
      <Testimonials />
      <Faq />
      <CallToAction />
    </>
  );
}
