import { useState } from "react";
import { inviteMember } from "@volt/api";
import { useActionState } from "volt-rs/actions";

import { FormField } from "@/components/forms/form-field";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";

/** Invites by email and shows the link too, so it can be shared without SMTP. */
export function InviteForm({ slug }: { slug: string }) {
  const [state, dispatch, pending, error] = useActionState(inviteMember, null);
  const [copied, setCopied] = useState(false);
  return (
    <div className="grid grid-cols-1 gap-4">
      <form action={dispatch} className="grid gap-4 sm:grid-cols-[minmax(0,1fr)_10rem_auto] sm:items-end">
        <input type="hidden" name="slug" value={slug} />
        <FormField name="email" label="Email" type="email" autoComplete="off" error={error} />
        <div className="grid gap-2">
          <Label htmlFor="role">Role</Label>
          <select
            id="role"
            name="role"
            defaultValue="member"
            className="h-9 rounded-md border border-input bg-transparent px-3 text-sm shadow-xs outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50"
          >
            <option value="member">Member</option>
            <option value="admin">Admin</option>
          </select>
        </div>
        <Button type="submit" disabled={pending}>
          Send invite
        </Button>
      </form>
      {error && !error.fieldErrors && <p className="text-sm text-destructive">{error.message}</p>}
      {state && !error && (
        <div className="grid grid-cols-1 gap-2 rounded-md border bg-muted/40 p-3 text-sm">
          <p>{state.message}</p>
          <div className="flex gap-2">
            <code className="min-w-0 flex-1 truncate rounded bg-background px-2 py-1 font-mono text-xs">{state.link}</code>
            <Button
              type="button"
              variant="outline"
              size="sm"
              onClick={() => navigator.clipboard.writeText(state.link).then(() => setCopied(true))}
            >
              {copied ? "Copied" : "Copy link"}
            </Button>
          </div>
        </div>
      )}
    </div>
  );
}
