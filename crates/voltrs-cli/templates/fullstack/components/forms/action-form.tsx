import { useState, type ReactNode } from "react";
import { useActionState, type Action } from "volt-rs/actions";

import { FormField, type FieldProps } from "@/components/forms/form-field";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

interface ActionFormProps<Input, Output> {
  /** A Rust action; it may redirect on success or return a `{ message }` notice. */
  action: Action<Input, Output>;
  fields: Omit<FieldProps, "error">[];
  submit: string;
  /** Hidden inputs, such as `next` or a token. */
  hidden?: Record<string, string | undefined>;
  variant?: "default" | "destructive" | "outline";
  /** Stretch the submit button across the form, as on the sign-in pages. */
  block?: boolean;
  className?: string;
  children?: ReactNode;
}

/**
 * A form bound to a Rust action: posts without JavaScript too, shows validation errors under their fields,
 * other errors above the button, and the `message` of a returned notice.
 */
export function ActionForm<Input, Output>({
  action,
  fields,
  submit,
  hidden = {},
  variant = "default",
  block = false,
  className,
  children,
}: ActionFormProps<Input, Output>) {
  const [state, dispatch, pending, error] = useActionState(action, null);
  // React resets a form after its action; keeping what was typed lets a failed submit be corrected in place.
  const [typed, setTyped] = useState<Record<string, string>>({});
  const formAction = (formData: FormData) => {
    const values: Record<string, string> = {};
    formData.forEach((value, name) => {
      if (typeof value === "string") values[name] = value;
    });
    setTyped(values);
    // Every volt action also takes FormData, which is what a form submits.
    (dispatch as (formData: FormData) => void)(formData);
  };
  const notice = (state as { message?: string } | null)?.message;
  return (
    <form action={formAction} className={cn("grid gap-4", className)}>
      {Object.entries(hidden).map(([name, value]) =>
        value === undefined ? null : <input key={name} type="hidden" name={name} value={value} />,
      )}
      {fields.map((field) => (
        <FormField
          key={field.name}
          {...field}
          defaultValue={field.type === "password" ? undefined : (typed[field.name] ?? field.defaultValue)}
          error={error}
        />
      ))}
      {children}
      {error && !error.fieldErrors && <p className="text-sm text-destructive">{error.message}</p>}
      {notice && !error && <p className="text-sm text-muted-foreground">{notice}</p>}
      <Button type="submit" variant={variant} disabled={pending} className={block ? "w-full" : "justify-self-start"}>
        {submit}
      </Button>
    </form>
  );
}
