import type { User } from "@volt/api";

import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar";

const initials = (name: string) =>
  name
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((part) => part[0]!.toUpperCase())
    .join("");

export function UserAvatar({ user, size }: { user: Pick<User, "name" | "image">; size?: "sm" | "default" | "lg" }) {
  return (
    <Avatar size={size}>
      {user.image && <AvatarImage src={user.image} alt="" />}
      <AvatarFallback className="bg-primary/15 text-xs font-medium text-primary">{initials(user.name)}</AvatarFallback>
    </Avatar>
  );
}
