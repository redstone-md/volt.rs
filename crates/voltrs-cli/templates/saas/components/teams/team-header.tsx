import type { Team } from "@volt/api";
import Link from "volt-rs/link";
import { usePathname } from "volt-rs/navigation";

import { PageHeader } from "@/components/app/page-header";
import { Badge } from "@/components/ui/badge";
import { teamLinks } from "@/lib/nav";
import { cn } from "@/lib/utils";

/** Title and tabs shared by a team's pages. */
export function TeamHeader({ team }: { team: Team }) {
  const pathname = usePathname();
  return (
    <>
      <PageHeader
        title={team.name}
        description={`/teams/${team.slug}`}
        actions={<Badge className="capitalize">{team.subscription.plan} plan</Badge>}
      />
      <nav className="-mt-4 mb-8 flex gap-1 border-b text-sm">
        {teamLinks(team.slug).map(({ href, label, icon: Icon }) => (
          <Link
            key={href}
            href={href}
            className={cn(
              "-mb-px flex items-center gap-2 border-b-2 border-transparent px-3 py-2 text-muted-foreground transition hover:text-foreground",
              pathname === href && "border-brand text-foreground",
            )}
          >
            {Icon && <Icon className="size-4" />}
            {label}
          </Link>
        ))}
      </nav>
    </>
  );
}
