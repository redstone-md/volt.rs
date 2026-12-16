import { Marquee } from "@/components/ui/marquee";

// Sample quotes: replace them with what your customers say.
const quotes = [
  { text: "We went from idea to paying teams in a weekend.", who: "Founder", where: "your next launch" },
  { text: "Invites, roles and billing just worked. We wrote features instead.", who: "CTO", where: "a small studio" },
  { text: "The server idles at a few dozen megabytes. Our hosting bill noticed.", who: "Engineer", where: "a bootstrapped SaaS" },
  { text: "Switching from SQLite to Postgres was one URL.", who: "Developer", where: "an internal tool" },
  { text: "The landing page looked finished before we touched it.", who: "Designer", where: "an agency" },
];

function Quote({ text, who, where }: (typeof quotes)[number]) {
  return (
    <figure className="w-72 shrink-0 rounded-xl border bg-card/60 p-5">
      <blockquote className="text-sm">“{text}”</blockquote>
      <figcaption className="mt-3 text-xs text-muted-foreground">
        {who}, {where}
      </figcaption>
    </figure>
  );
}

export function Testimonials() {
  return (
    <section className="py-16" aria-label="What people say">
      <div className="relative" data-motion="decorative">
        <Marquee pauseOnHover className="[--duration:45s]">
          {quotes.map((quote) => (
            <Quote key={quote.text} {...quote} />
          ))}
        </Marquee>
        <div className="pointer-events-none absolute inset-y-0 left-0 w-1/6 bg-gradient-to-r from-background" />
        <div className="pointer-events-none absolute inset-y-0 right-0 w-1/6 bg-gradient-to-l from-background" />
      </div>
    </section>
  );
}
