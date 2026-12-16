import { ActionError } from "volt-rs/actions";

/** Messages of a failed action: field errors as a list, other errors as one line. */
export function FormError({ error }: { error: unknown }) {
  if (!error) return null;
  const fields = error instanceof ActionError ? error.fieldErrors : undefined;
  const messages = fields ? Object.values(fields).flat() : [error instanceof Error ? error.message : "Something went wrong"];
  return (
    <ul className="space-y-1 rounded-md border border-destructive/30 bg-destructive/5 px-3 py-2 text-sm text-destructive">
      {messages.map((message) => (
        <li key={message}>{message}</li>
      ))}
    </ul>
  );
}
