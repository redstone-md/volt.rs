import Link from "volt-rs/link";

import GradientText from "@/components/GradientText";
import StarBorder from "@/components/StarBorder";

export function CallToAction() {
  return (
    <section className="mx-auto max-w-4xl px-6 pb-28 text-center">
      <h2 className="text-4xl font-semibold tracking-tight">
        <GradientText colors={["#a78bfa", "#38bdf8", "#a78bfa"]} animationSpeed={6}>
          Launch this week
        </GradientText>
      </h2>
      <p className="mx-auto mt-3 max-w-xl text-muted-foreground">Create an account, make a team, invite a friend.</p>
      <div className="mt-8 flex justify-center">
        <StarBorder as={Link} href="/sign-up" color="#a78bfa" duration={5} className="font-medium">
          Get started free
        </StarBorder>
      </div>
    </section>
  );
}
