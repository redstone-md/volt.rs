import { useActionState, type Action } from "volt-rs/actions";
import Link from "volt-rs/link";

import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";

export interface AuthField {
  name: string;
  label: string;
  type: "text" | "email" | "password";
  autoComplete: string;
}

interface AuthFormProps<Input> {
  title: string;
  description: string;
  /** A Rust action taking the form fields; it redirects on success. */
  action: Action<Input, null>;
  fields: AuthField[];
  submit: string;
  /** Local path to open after success, from `?next=`. */
  next?: string;
  alternate: { text: string; href: string; label: string };
}

/** Sign-in and sign-up form: posts without JavaScript too, and shows the Rust validation errors per field. */
export function AuthForm<Input>({ title, description, action, fields, submit, next, alternate }: AuthFormProps<Input>) {
  const [, dispatch, pending, error] = useActionState(action, null);
  // Every volt action also takes FormData, which is what a form submits.
  const formAction = dispatch as (formData: FormData) => void;
  return (
    <Card className="mx-auto max-w-sm">
      <CardHeader>
        <CardTitle>{title}</CardTitle>
        <CardDescription>{description}</CardDescription>
      </CardHeader>
      <form action={formAction}>
        <CardContent className="space-y-4">
          {next && <input type="hidden" name="next" value={next} />}
          {fields.map((field) => (
            <label key={field.name} className="block space-y-1.5 text-sm font-medium">
              <span>{field.label}</span>
              <Input name={field.name} type={field.type} autoComplete={field.autoComplete} required />
              {error?.fieldErrors?.[field.name]?.map((message) => (
                <span key={message} className="block text-xs font-normal text-destructive">
                  {message}
                </span>
              ))}
            </label>
          ))}
          {error && !error.fieldErrors && <p className="text-sm text-destructive">{error.message}</p>}
        </CardContent>
        <div className="mt-6 flex flex-col gap-3 px-6">
          <Button type="submit" className="w-full" disabled={pending}>
            {submit}
          </Button>
          <p className="text-sm text-muted-foreground">
            {alternate.text}{" "}
            <Link href={alternate.href} className="text-foreground underline">
              {alternate.label}
            </Link>
          </p>
        </div>
      </form>
    </Card>
  );
}
