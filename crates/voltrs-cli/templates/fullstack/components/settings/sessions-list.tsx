import { revokeOtherSessions, revokeSession, type Session } from "@volt/api";
import Form from "volt-rs/form";

import { Button } from "@/components/ui/button";

const formatTime = (seconds: number) =>
  new Date(seconds * 1000).toLocaleString("en-US", { dateStyle: "medium", timeStyle: "short", timeZone: "UTC" });

export function SessionsList({ sessions, current }: { sessions: Session[]; current: string }) {
  return (
    <div className="space-y-4">
      <ul className="divide-y rounded-md border text-sm">
        {sessions.map((session) => (
          <li key={session.id} className="flex items-center justify-between gap-4 px-4 py-3">
            <div className="min-w-0">
              <p className="truncate">{session.userAgent}</p>
              <p className="text-xs text-muted-foreground">
                Signed in {formatTime(session.createdAt)} UTC{session.id === current && " · this device"}
              </p>
            </div>
            {session.id !== current && (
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
      {sessions.length > 1 && (
        <Form action={revokeOtherSessions}>
          <Button type="submit" variant="outline" size="sm">
            Sign out other devices
          </Button>
        </Form>
      )}
    </div>
  );
}
