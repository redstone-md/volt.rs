import { CreditCard, Database, KeyRound, MailPlus, ShieldCheck, UsersRound } from "lucide-react";

import SpotlightCard from "@/components/SpotlightCard";

const features = [
  { icon: UsersRound, title: "Teams and roles", text: "Owners, admins and members, each team at its own URL." },
  { icon: MailPlus, title: "Invitations", text: "Email links bound to an address, with copyable links when SMTP is off." },
  { icon: CreditCard, title: "Stripe billing", text: "Checkout, the customer portal and signed webhooks that keep plans current." },
  { icon: ShieldCheck, title: "Seat limits", text: "Plans cap members and invitations; upgrades lift the cap at once." },
  { icon: KeyRound, title: "Sign-in that works", text: "Passwords, GitHub, Google and Discord, email verification and reset." },
  { icon: Database, title: "Your database", text: "SQLite, PostgreSQL, MySQL or MongoDB, with Redis for sessions." },
];

export function Features() {
  return (
    <section id="features" className="mx-auto max-w-6xl scroll-mt-20 px-6 py-24">
      <h2 className="text-3xl font-semibold tracking-tight">Everything before your first feature</h2>
      <p className="mt-2 text-muted-foreground">The plumbing every SaaS rebuilds, done once and yours to change.</p>
      <div className="mt-10 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {features.map(({ icon: Icon, title, text }) => (
          <SpotlightCard key={title} className="p-6" spotlightColor="rgba(167, 139, 250, 0.22)">
            <Icon className="size-5 text-brand" />
            <h3 className="mt-4 font-medium">{title}</h3>
            <p className="mt-1 text-sm text-muted-foreground">{text}</p>
          </SpotlightCard>
        ))}
      </div>
    </section>
  );
}
