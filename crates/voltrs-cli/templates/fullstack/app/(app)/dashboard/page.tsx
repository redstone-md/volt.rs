import { resendVerification, type PageProps } from "@volt/api";
import Link from "volt-rs/link";
import { CalendarDays, Link2, MonitorSmartphone } from "lucide-react";

import { PageHeader } from "@/components/app/page-header";
import { StatCard } from "@/components/app/stat-card";
import { ActionForm } from "@/components/forms/action-form";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";

export const metadata = { title: "Dashboard" };

export default function DashboardPage({ data }: PageProps<"/dashboard">) {
  const { viewer } = data;
  return (
    <>
      <PageHeader title={`Hi, ${viewer.name}`} description="Your account at a glance. Build your product from here." />
      {!viewer.emailVerified && (
        <Card className="mb-6 border-primary/40">
          <CardHeader>
            <CardTitle>Confirm your email</CardTitle>
            <CardDescription>We sent a link to {viewer.email}. Check the server log in development.</CardDescription>
          </CardHeader>
          <CardContent>
            <ActionForm action={resendVerification} fields={[]} submit="Send the link again" variant="outline" />
          </CardContent>
        </Card>
      )}
      <div className="grid gap-4 sm:grid-cols-3">
        <StatCard label="Signed-in devices" value={data.sessions} icon={MonitorSmartphone} />
        <StatCard label="Linked accounts" value={data.linkedAccounts} icon={Link2} />
        <StatCard label="Days as a member" value={data.memberDays} icon={CalendarDays} />
      </div>
      <Card className="mt-6">
        <CardHeader>
          <CardTitle>Next steps</CardTitle>
          <CardDescription>Add your first feature module next to `server/auth` and list it in `server/modules.rs`.</CardDescription>
        </CardHeader>
        <CardContent className="flex flex-wrap gap-2">
          <Button asChild variant="outline">
            <Link href="/settings">Account settings</Link>
          </Button>
          {viewer.role === "admin" && (
            <Button asChild variant="outline">
              <Link href="/admin/users">Manage users</Link>
            </Button>
          )}
        </CardContent>
      </Card>
    </>
  );
}
