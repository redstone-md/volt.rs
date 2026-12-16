import { removeMember, setMemberRole, type Member, type MemberRole, type User } from "@volt/api";
import Form from "volt-rs/form";

import { UserAvatar } from "@/components/app/user-avatar";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";

interface MembersListProps {
  slug: string;
  members: Member[];
  viewer: User;
  /** The viewer's role: admins and owners manage everyone but the owner. */
  role: MemberRole;
}

export function MembersList({ slug, members, viewer, role }: MembersListProps) {
  const manages = role !== "member";
  return (
    <ul className="divide-y rounded-md border text-sm">
      {members.map((member) => {
        const editable = manages && member.role !== "owner" && member.userId !== viewer.id;
        return (
          <li key={member.userId} className="flex flex-wrap items-center gap-3 px-4 py-3">
            <UserAvatar user={{ name: member.name, image: null }} />
            <div className="min-w-0 flex-1">
              <p className="truncate font-medium">
                {member.name}
                {member.userId === viewer.id && <span className="text-muted-foreground"> (you)</span>}
              </p>
              <p className="truncate text-xs text-muted-foreground">{member.email}</p>
            </div>
            <Badge variant={member.role === "member" ? "outline" : "secondary"} className="capitalize">
              {member.role}
            </Badge>
            {editable && (
              <div className="flex gap-1">
                <Form action={setMemberRole}>
                  <input type="hidden" name="slug" value={slug} />
                  <input type="hidden" name="userId" value={member.userId} />
                  <input type="hidden" name="role" value={member.role === "admin" ? "member" : "admin"} />
                  <Button type="submit" variant="ghost" size="sm">
                    {member.role === "admin" ? "Make member" : "Make admin"}
                  </Button>
                </Form>
                <Form action={removeMember}>
                  <input type="hidden" name="slug" value={slug} />
                  <input type="hidden" name="userId" value={member.userId} />
                  <Button type="submit" variant="ghost" size="sm" className="text-destructive">
                    Remove
                  </Button>
                </Form>
              </div>
            )}
          </li>
        );
      })}
    </ul>
  );
}
