import { ChevronDown } from "lucide-react";

const questions = [
  {
    q: "Can I try it without a Stripe account?",
    a: "Yes. In development, without STRIPE_SECRET_KEY, the billing page switches plans directly so every screen can be tried.",
  },
  {
    q: "Which database should I pick?",
    a: "SQLite needs no setup and is a fine start. PostgreSQL, MySQL and MongoDB work the same way; change DATABASE_URL and the cargo feature.",
  },
  {
    q: "Who pays, a user or a team?",
    a: "A team. Its owner subscribes, every member gets the plan, and the plan sets how many seats the team has.",
  },
  {
    q: "Can I add my own modules?",
    a: "Each feature is a module in server/modules with its own storage, pages and actions. Copy the teams module to start a new one.",
  },
];

export function Faq() {
  return (
    <section id="faq" className="mx-auto max-w-3xl scroll-mt-20 px-6 py-24">
      <h2 className="text-center text-3xl font-semibold tracking-tight">Questions</h2>
      <div className="mt-10 divide-y rounded-xl border">
        {questions.map(({ q, a }) => (
          <details key={q} className="group px-5 py-4">
            <summary className="flex cursor-pointer list-none items-center justify-between gap-4 font-medium">
              {q}
              <ChevronDown className="size-4 shrink-0 text-muted-foreground transition group-open:rotate-180" />
            </summary>
            <p className="mt-3 text-sm text-muted-foreground">{a}</p>
          </details>
        ))}
      </div>
    </section>
  );
}
