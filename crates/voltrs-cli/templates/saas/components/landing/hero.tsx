import Link from "volt-rs/link";
import { ArrowRight } from "lucide-react";

import Aurora from "@/components/Aurora";
import RotatingText from "@/components/RotatingText";
import ShinyText from "@/components/ShinyText";
import { Button } from "@/components/ui/button";

const audiences = ["your team", "your clients", "your agency", "your startup"];

export function Hero() {
  return (
    <section className="relative isolate overflow-hidden">
      <div className="absolute inset-0 -z-10 opacity-80" data-motion="decorative">
        <Aurora colorStops={["#7c3aed", "#38bdf8", "#a78bfa"]} amplitude={1.1} blend={0.6} speed={0.6} />
      </div>
      <div className="absolute inset-x-0 bottom-0 -z-10 h-48 bg-gradient-to-b from-transparent to-background" />
      <div className="mx-auto flex max-w-4xl flex-col items-center px-6 pt-28 pb-32 text-center">
        <span className="mb-6 rounded-full border border-border bg-background/40 px-3 py-1 text-xs backdrop-blur">
          <ShinyText text="Teams · Stripe billing · Rust server" speed={3} />
        </span>
        <h1 className="flex flex-wrap items-center justify-center gap-x-3 gap-y-2 text-5xl font-semibold tracking-tight sm:text-6xl">
          <span>The SaaS for</span>
          <RotatingText
            texts={audiences}
            mainClassName="overflow-hidden rounded-xl bg-brand px-3 py-1 text-white"
            staggerDuration={0.02}
            rotationInterval={2600}
          />
        </h1>
        <p className="mt-6 max-w-2xl text-lg text-muted-foreground">
          Accounts, teams with roles and invitations, plans with seat limits and Stripe subscriptions, ready on the
          first commit. Replace this copy with what your product does.
        </p>
        <div className="mt-10 flex flex-wrap justify-center gap-3">
          <Button asChild size="lg">
            <Link href="/sign-up">
              Start for free <ArrowRight />
            </Link>
          </Button>
          <Button asChild size="lg" variant="outline">
            <Link href="/pricing">See pricing</Link>
          </Button>
        </div>
      </div>
    </section>
  );
}
