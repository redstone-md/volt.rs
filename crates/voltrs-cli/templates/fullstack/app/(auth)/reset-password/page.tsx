import { resetPassword, type PageProps } from "@volt/api";
import Link from "volt-rs/link";

import { ActionForm } from "@/components/forms/action-form";

export const metadata = { title: "Set a new password", robots: { index: false } };

export default function ResetPasswordPage({ data }: PageProps<"/reset-password">) {
  const { token } = data;
  return (
    <div className="space-y-6">
      <div className="space-y-1">
        <h1 className="text-2xl font-semibold tracking-tight">Set a new password</h1>
        <p className="text-sm text-muted-foreground">Every device signed in to your account will be signed out.</p>
      </div>
      {token ? (
        <ActionForm
          action={resetPassword}
          hidden={{ token }}
          block
          fields={[{ name: "password", label: "New password", type: "password", autoComplete: "new-password" }]}
          submit="Save and sign in"
        />
      ) : (
        <p className="text-sm text-destructive">
          This page needs the link from the email. <Link href="/forgot-password" className="underline">Ask for a new one</Link>.
        </p>
      )}
    </div>
  );
}
