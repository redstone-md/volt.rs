import { changePassword, deleteAccount, updateProfile, type PageProps } from "@volt/api";

import { PageHeader } from "@/components/app/page-header";
import { ActionForm } from "@/components/forms/action-form";
import { LinkedAccounts } from "@/components/settings/linked-accounts";
import { SettingsSection } from "@/components/settings/section";
import { SessionsList } from "@/components/settings/sessions-list";

export const metadata = { title: "Settings" };

export default function SettingsPage({ data, searchParams }: PageProps<"/settings">) {
  const { viewer } = data;
  const error = typeof searchParams.error === "string" ? searchParams.error : undefined;
  return (
    <>
      <PageHeader title="Settings" description="Your profile, sign-in methods and devices." />
      {error && <p className="mb-6 rounded-md border border-destructive/40 p-3 text-sm text-destructive">{error}</p>}
      <div className="grid grid-cols-1 gap-6">
        <SettingsSection title="Profile" description="How other people see you.">
          <ActionForm
            action={updateProfile}
            fields={[
              { name: "name", label: "Name", defaultValue: viewer.name, autoComplete: "name" },
              { name: "image", label: "Avatar URL", type: "url", defaultValue: viewer.image ?? "", required: false },
            ]}
            submit="Save profile"
          />
        </SettingsSection>
        <SettingsSection
          title="Password"
          description={data.hasPassword ? "Changing it signs out your other devices." : "Add a password to sign in with your email too."}
        >
          <ActionForm
            action={changePassword}
            fields={[
              ...(data.hasPassword
                ? [{ name: "currentPassword", label: "Current password", type: "password" as const, autoComplete: "current-password" }]
                : []),
              { name: "newPassword", label: "New password", type: "password", autoComplete: "new-password" },
            ]}
            submit={data.hasPassword ? "Change password" : "Set password"}
          />
        </SettingsSection>
        <SettingsSection title="Sign-in methods" description="Providers you can sign in with.">
          <LinkedAccounts providers={data.providers} linked={data.linked} />
        </SettingsSection>
        <SettingsSection title="Devices" description="Revoking a device signs it out on its next request.">
          <SessionsList sessions={data.sessions} current={data.currentSession} />
        </SettingsSection>
        <SettingsSection danger title="Delete account" description="This removes your account, sessions and linked providers.">
          <ActionForm
            action={deleteAccount}
            variant="destructive"
            fields={[{ name: "confirm", label: `Type ${viewer.email} to confirm`, autoComplete: "off" }]}
            submit="Delete my account"
          />
        </SettingsSection>
      </div>
    </>
  );
}
