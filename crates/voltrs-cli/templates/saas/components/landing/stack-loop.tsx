import LogoLoop from "@/components/LogoLoop";

const stack = ["Rust", "React 19", "Stripe", "PostgreSQL", "MySQL", "SQLite", "MongoDB", "Redis", "Tailwind CSS", "OAuth 2.0"];

/** A slow strip of the technologies inside, as a stand-in for customer logos. */
export function StackLoop() {
  const logos = stack.map((name) => ({
    node: <span className="text-lg font-medium whitespace-nowrap text-muted-foreground">{name}</span>,
    title: name,
  }));
  return (
    <section aria-label="Built with" className="border-y bg-card/30 py-8" data-motion="decorative">
      <LogoLoop logos={logos} speed={60} gap={56} logoHeight={28} pauseOnHover fadeOut fadeOutColor="var(--background)" />
    </section>
  );
}
