import { signUp } from "@volt/api";

import { AuthForm } from "@/components/auth-form";

export const metadata = { title: "Create an account" };

export default function SignUpPage() {
  return (
    <AuthForm
      title="Create an account"
      description="The first account becomes the admin."
      action={signUp}
      fields={[
        { name: "name", label: "Name", type: "text", autoComplete: "name" },
        { name: "email", label: "Email", type: "email", autoComplete: "email" },
        { name: "password", label: "Password", type: "password", autoComplete: "new-password" },
      ]}
      submit="Create account"
      alternate={{ text: "Already registered?", href: "/sign-in", label: "Sign in" }}
    />
  );
}
