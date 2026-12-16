import { signUp, type PageProps } from "@volt/api";
import Link from "volt-rs/link";

import { OAuthButtons } from "@/components/auth/oauth-buttons";
import { ActionForm } from "@/components/forms/action-form";
import { withNext } from "@/lib/next";

export const metadata = { title: "Create an account" };

export default function SignUpPage({ data, searchParams }: PageProps<"/sign-up">) {
  const next = typeof searchParams.next === "string" ? searchParams.next : undefined;
  return (
    <div className="space-y-6">
      <div className="space-y-1">
        <h1 className="text-2xl font-semibold tracking-tight">Create an account</h1>
        <p className="text-sm text-muted-foreground">The first account becomes the admin.</p>
      </div>
      {data.error && <p className="rounded-md border border-destructive/40 p-3 text-sm text-destructive">{data.error}</p>}
      <OAuthButtons providers={data.providers} next={next} />
      <ActionForm
        action={signUp}
        hidden={{ next }}
        block
        fields={[
          { name: "name", label: "Name", autoComplete: "name" },
          { name: "email", label: "Email", type: "email", autoComplete: "email" },
          { name: "password", label: "Password", type: "password", autoComplete: "new-password" },
        ]}
        submit="Create account"
      />
      <p className="text-sm text-muted-foreground">
        Already registered?{" "}
        <Link href={withNext("/sign-in", next)} className="text-foreground underline underline-offset-4">
          Sign in
        </Link>
      </p>
    </div>
  );
}
