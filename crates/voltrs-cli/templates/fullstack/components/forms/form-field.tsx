import type { ActionError } from "volt-rs/actions";

import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

export interface FieldProps {
  name: string;
  label: string;
  type?: "text" | "email" | "password" | "url";
  autoComplete?: string;
  defaultValue?: string;
  required?: boolean;
  /** The action error whose field messages belong under this input. */
  error?: ActionError | null;
}

/** A labelled input with the Rust validation messages for its field. */
export function FormField({ name, label, type = "text", autoComplete, defaultValue, required = true, error }: FieldProps) {
  const messages = error?.fieldErrors?.[name] ?? [];
  return (
    <div className="grid gap-2">
      <Label htmlFor={name}>{label}</Label>
      <Input
        id={name}
        name={name}
        type={type}
        autoComplete={autoComplete}
        defaultValue={defaultValue}
        required={required}
        aria-invalid={messages.length > 0 || undefined}
      />
      {messages.map((message) => (
        <p key={message} className="text-xs text-destructive">
          {message}
        </p>
      ))}
    </div>
  );
}
