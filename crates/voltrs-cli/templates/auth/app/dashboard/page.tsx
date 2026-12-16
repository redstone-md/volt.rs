import { revokeSession, signOut, type PageProps } from "@volt/api";
import Form from "volt-rs/form";

import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";

export const metadata = { title: "Dashboard" };

const formatTime = (seconds: number) =>
  new Date(seconds * 1000).toLocaleString("en-US", { dateStyle: "medium", timeStyle: "short", timeZone: "UTC" });

export default function DashboardPage({ data }: PageProps<"/dashboard">) {
  return (
    <div className="space-y-8">
      <section className="flex items-start justify-between gap-4">
        <div className="space-y-1">
          <h1 className="text-3xl font-bold tracking-tight">Hi, {data.user.name}</h1>
          <p className="text-muted-foreground">
            {data.user.email} · {data.user.admin ? "admin" : "member"}
          </p>
        </div>
        <Form action={signOut}>
          <Button type="submit" variant="outline">
            Sign out
          </Button>
        </Form>
      </section>
      <Card>
        <CardHeader>
          <CardTitle>Sessions</CardTitle>
          <CardDescription>Devices signed in to this account. Revoking one signs it out on its next request.</CardDescription>
        </CardHeader>
        <CardContent>
          <ul className="divide-y rounded-md border text-sm">
            {data.sessions.map((session) => (
              <li key={session.id} className="flex items-center justify-between gap-4 px-3 py-2">
                <div className="min-w-0">
                  <p className="truncate">{session.userAgent}</p>
                  <p className="text-xs text-muted-foreground">
                    Signed in {formatTime(session.createdAt)} UTC
                    {session.id === data.currentSession && " · this device"}
                  </p>
                </div>
                {session.id !== data.currentSession && (
                  <Form action={revokeSession}>
                    <input type="hidden" name="id" value={session.id} />
                    <Button type="submit" variant="ghost" size="sm">
                      Revoke
                    </Button>
                  </Form>
                )}
              </li>
            ))}
          </ul>
        </CardContent>
      </Card>
    </div>
  );
}
