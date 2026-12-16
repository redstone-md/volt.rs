import Link from "volt-rs/link";

import { Button } from "@/components/ui/button";

/** Rendered with status 401 when the `signed_in` guard finds no live session, e.g. after a revoke. */
export default function Unauthorized() {
  return (
    <div className="space-y-4">
      <h1 className="text-2xl font-bold tracking-tight">Your session has ended</h1>
      <p className="text-muted-foreground">Sign in again to continue.</p>
      <Button asChild>
        <Link href="/sign-in">Sign in</Link>
      </Button>
    </div>
  );
}
