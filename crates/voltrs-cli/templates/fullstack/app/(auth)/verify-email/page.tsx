import { verifyEmail, type PageProps } from "@volt/api";

import { ActionForm } from "@/components/forms/action-form";

export const metadata = { title: "Confirm your email", robots: { index: false } };

// The link only opens this page; confirming takes a click, so mail scanners that open links do not use it up.
export default function VerifyEmailPage({ data }: PageProps<"/verify-email">) {
  const { token } = data;
  return (
    <div className="space-y-6">
      <div className="space-y-1">
        <h1 className="text-2xl font-semibold tracking-tight">Confirm your email</h1>
        <p className="text-sm text-muted-foreground">One click and your address is confirmed.</p>
      </div>
      <ActionForm action={verifyEmail} hidden={{ token }} fields={[]} submit="Confirm my email" block />
    </div>
  );
}
