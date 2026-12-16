import { deleteTeam, leaveTeam, renameTeam, type PageProps } from "@volt/api";

import { ActionForm } from "@/components/forms/action-form";
import { SettingsSection } from "@/components/settings/section";
import { InvitationsList } from "@/components/teams/invitations-list";
import { InviteForm } from "@/components/teams/invite-form";
import { MembersList } from "@/components/teams/members-list";
import { TeamHeader } from "@/components/teams/team-header";

export const metadata = { title: "Team" };

export default function TeamPage({ data }: PageProps<"/teams/[slug]">) {
  const { team, role, viewer } = data;
  const admin = role !== "member";
  return (
    <>
      <TeamHeader team={team} />
      <div className="grid grid-cols-1 gap-6">
        <SettingsSection title="Members" description={`${data.members.length} people in ${team.name}.`}>
          <MembersList slug={team.slug} members={data.members} viewer={viewer} role={role} />
        </SettingsSection>
        {admin && (
          <>
            <SettingsSection title="Invite people" description="They join after signing in with the invited address.">
              <InviteForm slug={team.slug} />
            </SettingsSection>
            <SettingsSection title="Pending invitations" description="Invitations count as seats until they expire.">
              <InvitationsList slug={team.slug} invitations={data.invitations} />
            </SettingsSection>
            <SettingsSection title="Team name" description="Shown to members; the URL stays the same.">
              <ActionForm
                action={renameTeam}
                hidden={{ slug: team.slug }}
                fields={[{ name: "name", label: "Name", defaultValue: team.name }]}
                submit="Save name"
              />
            </SettingsSection>
          </>
        )}
        {role === "owner" ? (
          <SettingsSection danger title="Delete team" description="Removes the team, its members and invitations.">
            <ActionForm action={deleteTeam} hidden={{ slug: team.slug }} variant="destructive" fields={[]} submit="Delete team" />
          </SettingsSection>
        ) : (
          <SettingsSection danger title="Leave team" description="You will need a new invitation to come back.">
            <ActionForm action={leaveTeam} hidden={{ slug: team.slug }} variant="destructive" fields={[]} submit="Leave team" />
          </SettingsSection>
        )}
      </div>
    </>
  );
}
