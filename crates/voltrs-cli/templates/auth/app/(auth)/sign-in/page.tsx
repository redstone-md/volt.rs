import { signIn } from "@volt/api";
import type { PageProps } from "volt-rs";

import { AuthForm } from "@/components/auth-form";

export const metadata = { title: "Sign in" };

export default function SignInPage({ searchParams }: PageProps) {
  const next = typeof searchParams.next === "string" ? searchParams.next : undefined;
  return (
    <AuthForm
      title="Sign in"
      description="Welcome back."
      action={signIn}
      fields={[
        { name: "email", label: "Email", type: "email", autoComplete: "email" },
        { name: "password", label: "Password", type: "password", autoComplete: "current-password" },
      ]}
      submit="Sign in"
      next={next}
      alternate={{ text: "No account yet?", href: "/sign-up", label: "Create one" }}
    />
  );
}
