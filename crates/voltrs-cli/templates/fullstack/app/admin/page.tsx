import type { PageProps } from "@volt/api";
import { Database, HardDrive, Mail, Users } from "lucide-react";

import { PageHeader } from "@/components/app/page-header";
import { StatCard } from "@/components/app/stat-card";
import { Card, CardContent } from "@/components/ui/card";

export const metadata = { title: "Admin" };

export default function AdminPage({ data }: PageProps<"/admin">) {
  const services = [
    { label: "Database", value: data.database, icon: Database },
    { label: "Cache and sessions", value: data.cache, icon: HardDrive },
    { label: "Email", value: data.mail === "log" ? "printed to the log" : data.mail, icon: Mail },
  ];
  return (
    <>
      <PageHeader title="Admin" description="Only admins get here: the loader runs the `admin` guard after `signed_in`." />
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <StatCard label="Users" value={data.users} icon={Users} />
        {services.map(({ label, value, icon: Icon }) => (
          <Card key={label}>
            <CardContent className="space-y-3">
              <div className="flex items-center justify-between text-sm text-muted-foreground">
                {label}
                <Icon className="size-4" />
              </div>
              <p className="text-lg font-medium capitalize">{value}</p>
            </CardContent>
          </Card>
        ))}
      </div>
    </>
  );
}
