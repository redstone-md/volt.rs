import { revokeInvitation, type Invitation } from "@volt/api";
import Form from "volt-rs/form";

import { formatDate } from "@/components/billing/format";
import { Button } from "@/components/ui/button";

export function InvitationsList({ slug, invitations }: { slug: string; invitations: Invitation[] }) {
  if (invitations.length === 0) return <p className="text-sm text-muted-foreground">No pending invitations.</p>;
  return (
    <ul className="divide-y rounded-md border text-sm">
      {invitations.map((invitation) => (
        <li key={invitation.id} className="flex items-center gap-3 px-4 py-3">
          <div className="min-w-0 flex-1">
            <p className="truncate">{invitation.email}</p>
            <p className="text-xs text-muted-foreground">
              {invitation.role} · expires {formatDate(invitation.expiresAt)}
            </p>
          </div>
          <Form action={revokeInvitation}>
            <input type="hidden" name="slug" value={slug} />
            <input type="hidden" name="id" value={invitation.id} />
            <Button type="submit" variant="ghost" size="sm">
              Revoke
            </Button>
          </Form>
        </li>
      ))}
    </ul>
  );
}
