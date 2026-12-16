import { createTeam, type PageProps } from "@volt/api";
import Link from "volt-rs/link";
import { ChevronRight, UsersRound } from "lucide-react";

import { PageHeader } from "@/components/app/page-header";
import { ActionForm } from "@/components/forms/action-form";
import { SettingsSection } from "@/components/settings/section";
import { Badge } from "@/components/ui/badge";

export const metadata = { title: "Teams" };

export default function TeamsPage({ data }: PageProps<"/teams">) {
  return (
    <>
      <PageHeader title="Teams" description="Workspaces you share with other people. Each team has its own plan." />
      <div className="grid grid-cols-1 gap-6">
        {data.teams.length === 0 ? (
          <div className="rounded-xl border border-dashed p-10 text-center text-sm text-muted-foreground">
            <UsersRound className="mx-auto mb-3 size-6" />
            You are not in a team yet. Create one below or open an invitation link.
          </div>
        ) : (
          <ul className="divide-y rounded-xl border">
            {data.teams.map(({ team, role, members }) => (
              <li key={team.id}>
                <Link href={`/teams/${team.slug}`} className="flex items-center gap-4 px-5 py-4 transition hover:bg-accent/50">
                  <span className="grid size-9 place-items-center rounded-md bg-brand/15 font-medium text-brand">
                    {team.name.slice(0, 1).toUpperCase()}
                  </span>
                  <div className="min-w-0 flex-1">
                    <p className="truncate font-medium">{team.name}</p>
                    <p className="text-xs text-muted-foreground">
                      {members} {members === 1 ? "member" : "members"} · {role}
                    </p>
                  </div>
                  <Badge variant="outline" className="capitalize">
                    {team.subscription.plan}
                  </Badge>
                  <ChevronRight className="size-4 text-muted-foreground" />
                </Link>
              </li>
            ))}
          </ul>
        )}
        <SettingsSection title="Create a team" description="You become its owner and can invite people right away.">
          <ActionForm action={createTeam} fields={[{ name: "name", label: "Team name", autoComplete: "organization" }]} submit="Create team" />
        </SettingsSection>
      </div>
    </>
  );
}
