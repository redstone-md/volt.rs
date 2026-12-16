import { signIn, type PageProps } from "@volt/api";
import Link from "volt-rs/link";

import { OAuthButtons } from "@/components/auth/oauth-buttons";
import { ActionForm } from "@/components/forms/action-form";
import { withNext } from "@/lib/next";

export const metadata = { title: "Sign in" };

export default function SignInPage({ data, searchParams }: PageProps<"/sign-in">) {
  const next = typeof searchParams.next === "string" ? searchParams.next : undefined;
  return (
    <div className="space-y-6">
      <div className="space-y-1">
        <h1 className="text-2xl font-semibold tracking-tight">Welcome back</h1>
        <p className="text-sm text-muted-foreground">Sign in to your account.</p>
      </div>
      {data.error && <p className="rounded-md border border-destructive/40 p-3 text-sm text-destructive">{data.error}</p>}
      <OAuthButtons providers={data.providers} next={next} />
      <ActionForm
        action={signIn}
        hidden={{ next }}
        block
        fields={[
          { name: "email", label: "Email", type: "email", autoComplete: "email" },
          { name: "password", label: "Password", type: "password", autoComplete: "current-password" },
        ]}
        submit="Sign in"
      >
        <Link href="/forgot-password" className="-mt-2 justify-self-end text-xs text-muted-foreground hover:text-foreground">
          Forgot your password?
        </Link>
      </ActionForm>
      <p className="text-sm text-muted-foreground">
        No account yet?{" "}
        <Link href={withNext("/sign-up", next)} className="text-foreground underline underline-offset-4">
          Create one
        </Link>
      </p>
    </div>
  );
}
