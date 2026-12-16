import type { ApiKey, CreatedKey } from "@volt/api";
import { createApiKey, revokeApiKey } from "@volt/api";
import { Copy, KeyRound } from "lucide-react";
import { useState } from "react";
import { useAction } from "volt-rs/actions";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";

import { FormError } from "./form-error";

const date = (unix?: number | null) => (unix ? new Date(unix * 1000).toLocaleString() : "Never");

/** Lists exchange keys, creates new ones and shows a new key's secret once. */
export function ApiKeys({ keys }: { keys: ApiKey[] }) {
  const create = useAction(createApiKey, { refresh: true });
  const revoke = useAction(revokeApiKey, { refresh: true });
  const [created, setCreated] = useState<CreatedKey | null>(null);
  const submit = async (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const element = event.currentTarget;
    const result = await create.run({ name: String(new FormData(element).get("name")) }).catch(() => null);
    if (result) {
      setCreated(result);
      element.reset();
    }
  };
  return (
    <div className="space-y-4">
      <form onSubmit={submit} className="flex gap-2">
        <Input name="name" placeholder="Key name, e.g. 1C or ERP" required className="max-w-xs" />
        <Button type="submit" disabled={create.pending}>
          <KeyRound /> Create key
        </Button>
      </form>
      <FormError error={create.error ?? revoke.error} />
      {created && (
        <div className="space-y-2 rounded-lg border border-emerald-500/40 bg-emerald-500/5 p-4 text-sm">
          <p className="font-medium">Copy the key for “{created.key.name}” now. It is not shown again.</p>
          <div className="flex gap-2">
            <code className="flex-1 overflow-x-auto rounded bg-muted px-2 py-1.5 font-mono text-xs">{created.secret}</code>
            <Button type="button" size="sm" variant="outline" onClick={() => navigator.clipboard.writeText(created.secret)}>
              <Copy /> Copy
            </Button>
          </div>
        </div>
      )}
      <div className="rounded-lg border">
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Name</TableHead>
              <TableHead>Prefix</TableHead>
              <TableHead>Created</TableHead>
              <TableHead>Last used</TableHead>
              <TableHead />
            </TableRow>
          </TableHeader>
          <TableBody>
            {keys.map((key) => (
              <TableRow key={key.id}>
                <TableCell className="font-medium">{key.name}</TableCell>
                <TableCell className="font-mono text-xs">vsk_{key.prefix}_…</TableCell>
                <TableCell className="text-muted-foreground">{date(key.createdAt)}</TableCell>
                <TableCell className="text-muted-foreground">{date(key.lastUsedAt)}</TableCell>
                <TableCell className="text-right">
                  <Button variant="ghost" size="sm" className="text-destructive" disabled={revoke.pending} onClick={() => revoke.run({ id: key.id }).catch(() => null)}>
                    Revoke
                  </Button>
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
        {keys.length === 0 && <p className="p-6 text-center text-sm text-muted-foreground">No keys yet.</p>}
      </div>
    </div>
  );
}
