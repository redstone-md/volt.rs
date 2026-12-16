import type { ErrorProps } from "volt-rs";
import Link from "volt-rs/link";

import { Button } from "@/components/ui/button";

// A guard that refuses a loader answers with its status; the root error page renders it.
const messages: Record<number, { title: string; text: string; href: string; action: string }> = {
  401: { title: "Your session has ended", text: "Sign in again to continue.", href: "/sign-in", action: "Sign in" },
  403: { title: "Admins only", text: "Your account can't open this page.", href: "/dashboard", action: "Back to the dashboard" },
};

export default function ErrorPage({ error, reset }: ErrorProps) {
  const message = error.status ? messages[error.status] : undefined;
  return (
    <div className="mx-auto flex min-h-[60vh] max-w-md flex-col items-center justify-center gap-4 px-6 text-center">
      <h1 className="text-2xl font-semibold tracking-tight">{message?.title ?? "Something went wrong"}</h1>
      <p className="text-muted-foreground">{message?.text ?? error.message}</p>
      {message ? (
        <Button asChild variant="outline">
          <Link href={message.href}>{message.action}</Link>
        </Button>
      ) : (
        <Button variant="outline" onClick={reset}>
          Try again
        </Button>
      )}
    </div>
  );
}
