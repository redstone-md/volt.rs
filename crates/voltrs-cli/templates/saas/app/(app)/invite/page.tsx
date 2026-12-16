import { acceptInvitation, type PageProps } from "@volt/api";
import Link from "volt-rs/link";
import { MailOpen } from "lucide-react";

import { ActionForm } from "@/components/forms/action-form";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";

export const metadata = { title: "Invitation" };

export default function InvitePage({ data }: PageProps<"/invite">) {
  const mismatch = data.email && data.email.toLowerCase() !== data.viewer.email.toLowerCase();
  return (
    <div className="mx-auto max-w-md pt-10">
      <Card>
        <CardHeader>
          <MailOpen className="mb-2 size-6 text-brand" />
          <CardTitle>{data.team ? `Join ${data.team.name}` : "Invitation"}</CardTitle>
          <CardDescription>
            {data.error ?? (mismatch ? `This invitation is for ${data.email}; you are signed in as ${data.viewer.email}.` : `Invited as ${data.email}.`)}
          </CardDescription>
        </CardHeader>
        <CardContent>
          {data.team && !mismatch ? (
            <ActionForm action={acceptInvitation} hidden={{ token: data.token }} fields={[]} submit="Accept invitation" block />
          ) : (
            <Button asChild variant="outline">
              <Link href="/teams">Go to your teams</Link>
            </Button>
          )}
        </CardContent>
      </Card>
    </div>
  );
}
