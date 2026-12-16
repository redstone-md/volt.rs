import { forgotPassword } from "@volt/api";
import Link from "volt-rs/link";

import { ActionForm } from "@/components/forms/action-form";

export const metadata = { title: "Reset your password" };

export default function ForgotPasswordPage() {
  return (
    <div className="space-y-6">
      <div className="space-y-1">
        <h1 className="text-2xl font-semibold tracking-tight">Reset your password</h1>
        <p className="text-sm text-muted-foreground">We will email you a link to set a new one.</p>
      </div>
      <ActionForm
        action={forgotPassword}
        block
        fields={[{ name: "email", label: "Email", type: "email", autoComplete: "email" }]}
        submit="Send the link"
      />
      <Link href="/sign-in" className="block text-sm text-muted-foreground hover:text-foreground">
        Back to sign in
      </Link>
    </div>
  );
}
