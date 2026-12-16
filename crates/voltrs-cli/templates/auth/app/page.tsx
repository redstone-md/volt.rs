import Link from "volt-rs/link";

import { Button } from "@/components/ui/button";

const layers = [
  ["middleware.ts", "redirects to /sign-in when there is no session cookie, before anything renders"],
  ["server/auth/guards.rs", "checks the session on every loader and action, hands the user to the handler"],
  ["unauthorized.tsx / forbidden.tsx", "render with 401 or 403 when a guard refuses the page"],
  ["server/auth/sessions.rs", "keeps sessions on the server, so signing out revokes them"],
];

export default function Home() {
  return (
    <div className="space-y-8">
      <section className="space-y-3">
        <h1 className="text-3xl font-bold tracking-tight">Accounts on a Rust server</h1>
        <p className="text-muted-foreground">
          Passwords are hashed with Argon2, the session id travels in an encrypted cookie, and every form works
          without JavaScript.
        </p>
        <div className="flex gap-3">
          <Button asChild>
            <Link href="/sign-up">Create an account</Link>
          </Button>
          <Button asChild variant="outline">
            <Link href="/dashboard">Open the dashboard</Link>
          </Button>
        </div>
      </section>
      <ul className="divide-y rounded-md border text-sm">
        {layers.map(([file, role]) => (
          <li key={file} className="flex flex-col gap-1 px-4 py-3 sm:flex-row sm:gap-4">
            <code className="shrink-0 font-medium sm:w-60">{file}</code>
            <span className="text-muted-foreground">{role}</span>
          </li>
        ))}
      </ul>
    </div>
  );
}
