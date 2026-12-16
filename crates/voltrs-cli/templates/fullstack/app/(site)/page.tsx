import Link from "volt-rs/link";
import { ArrowRight, Database, KeyRound, Mail, MonitorSmartphone, ShieldCheck, Users } from "lucide-react";

import BlurText from "@/components/BlurText";
import DarkVeil from "@/components/DarkVeil";
import ShinyText from "@/components/ShinyText";
import SpotlightCard from "@/components/SpotlightCard";
import { Button } from "@/components/ui/button";

const features = [
  { icon: KeyRound, title: "Email and OAuth", text: "Passwords hashed with Argon2, plus GitHub, Google and Discord with PKCE." },
  { icon: Mail, title: "Verification and reset", text: "One-time links by SMTP, stored as hashes and used once." },
  { icon: MonitorSmartphone, title: "Sessions per device", text: "Server-side sessions you can list and revoke, in the database or Redis." },
  { icon: Database, title: "Any database", text: "SQLite, PostgreSQL and MySQL through SeaORM, or MongoDB, chosen by URL." },
  { icon: ShieldCheck, title: "Guards and limits", text: "Rust guards on every loader and action, rate limits on sign-in and email." },
  { icon: Users, title: "Admin area", text: "Search users, change roles and remove accounts. The first account is the admin." },
];

const stack = ["SQLite", "PostgreSQL", "MySQL", "MongoDB", "Redis", "SMTP", "GitHub", "Google", "Discord"];

export default function Home() {
  return (
    <>
      <section className="relative isolate overflow-hidden">
        <div className="absolute inset-0 -z-10 opacity-70" data-motion="decorative">
          <DarkVeil speed={0.4} glow={0.5} />
        </div>
        <div className="absolute inset-x-0 bottom-0 -z-10 h-40 bg-gradient-to-b from-transparent to-background" />
        <div className="mx-auto flex max-w-4xl flex-col items-center px-6 pt-28 pb-32 text-center">
          <span className="mb-6 rounded-full border border-border bg-background/40 px-3 py-1 text-xs backdrop-blur">
            <ShinyText text="Rust server · React pages · ~20 MB of memory" speed={3} />
          </span>
          <h1 className="sr-only">Ship accounts on day one</h1>
          <div aria-hidden="true">
            <BlurText
              text="Ship accounts on day one"
              animateBy="words"
              delay={120}
              className="justify-center text-5xl font-semibold tracking-tight text-balance sm:text-6xl"
            />
          </div>
          <p className="mt-6 max-w-2xl text-lg text-muted-foreground">
            Sign-up, OAuth, email links, sessions and an admin area, on the database you already run. Everything in
            this starter is yours to change.
          </p>
          <div className="mt-10 flex flex-wrap justify-center gap-3">
            <Button asChild size="lg">
              <Link href="/sign-up">
                Create an account <ArrowRight />
              </Link>
            </Button>
            <Button asChild size="lg" variant="outline">
              <Link href="/sign-in">Sign in</Link>
            </Button>
          </div>
        </div>
      </section>

      <section id="features" className="mx-auto max-w-6xl scroll-mt-20 px-6 py-24">
        <h2 className="text-3xl font-semibold tracking-tight">What is already done</h2>
        <p className="mt-2 text-muted-foreground">The parts every product needs before its first feature.</p>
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

      <section id="stack" className="mx-auto max-w-6xl scroll-mt-20 px-6 pb-28">
        <div className="rounded-2xl border bg-card/50 p-10 text-center">
          <h2 className="text-2xl font-semibold tracking-tight">Plug in your infrastructure</h2>
          <p className="mx-auto mt-2 max-w-xl text-muted-foreground">
            Pick drivers at creation with <code className="font-mono text-foreground">--db</code> and{" "}
            <code className="font-mono text-foreground">--cache</code>, switch later with a cargo feature and a URL.
          </p>
          <ul className="mt-8 flex flex-wrap justify-center gap-2">
            {stack.map((name) => (
              <li key={name} className="rounded-full border px-4 py-1.5 text-sm text-muted-foreground">
                {name}
              </li>
            ))}
          </ul>
        </div>
      </section>
    </>
  );
}
