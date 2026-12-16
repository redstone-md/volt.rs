import Link from "volt-rs/link";

import { Button } from "@/components/ui/button";

/** Rendered with status 403 when the `admin` guard refuses a page. */
export default function Forbidden() {
  return (
    <div className="space-y-4">
      <h1 className="text-2xl font-bold tracking-tight">Admins only</h1>
      <p className="text-muted-foreground">Your account can't open this page.</p>
      <Button asChild variant="outline">
        <Link href="/dashboard">Back to the dashboard</Link>
      </Button>
    </div>
  );
}
