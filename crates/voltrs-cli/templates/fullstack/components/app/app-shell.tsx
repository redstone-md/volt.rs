import type { ReactNode } from "react";
import { signOut, type User } from "@volt/api";
import Form from "volt-rs/form";
import Link from "volt-rs/link";
import { usePathname } from "volt-rs/navigation";
import { LogOut, ShieldCheck } from "lucide-react";

import { UserAvatar } from "@/components/app/user-avatar";
import { Brand } from "@/components/site/brand";
import { Button } from "@/components/ui/button";
import type { NavLink } from "@/lib/nav";
import { cn } from "@/lib/utils";

interface AppShellProps {
  links: NavLink[];
  /** The signed-in user, from the page loader's `viewer` field. */
  viewer?: User;
  children: ReactNode;
}

/** Sidebar layout of signed-in pages; on small screens the links move to a bar on top. */
export function AppShell({ links, viewer, children }: AppShellProps) {
  const pathname = usePathname();
  const all = viewer?.role === "admin" && !links.some((l) => l.href.startsWith("/admin"))
    ? [...links, { href: "/admin", label: "Admin", icon: ShieldCheck }]
    : links;
  const active = (href: string) => pathname === href || (href !== "/admin" && pathname.startsWith(`${href}/`));
  return (
    <div className="min-h-screen lg:grid lg:grid-cols-[16rem_minmax(0,1fr)]">
      <aside className="flex flex-col border-b bg-card/40 lg:sticky lg:top-0 lg:h-screen lg:border-r lg:border-b-0">
        <div className="flex h-16 items-center px-5">
          <Brand />
          {viewer && (
            <Form action={signOut} className="ml-auto lg:hidden">
              <Button type="submit" variant="ghost" size="icon" aria-label="Sign out">
                <LogOut />
              </Button>
            </Form>
          )}
        </div>
        <nav className="flex gap-1 overflow-x-auto px-3 pb-3 lg:flex-1 lg:flex-col lg:pb-0">
          {all.map(({ href, label, icon: Icon }) => (
            <Link
              key={href}
              href={href}
              className={cn(
                "flex shrink-0 items-center gap-3 rounded-md px-3 py-2 text-sm text-muted-foreground transition hover:bg-accent hover:text-foreground",
                active(href) && "bg-accent text-foreground",
              )}
            >
              {Icon && <Icon className="size-4" />}
              {label}
            </Link>
          ))}
        </nav>
        {viewer && (
          <div className="hidden items-center gap-3 border-t p-4 lg:flex">
            <UserAvatar user={viewer} />
            <div className="min-w-0 flex-1 text-sm">
              <p className="truncate font-medium">{viewer.name}</p>
              <p className="truncate text-xs text-muted-foreground">{viewer.email}</p>
            </div>
            <Form action={signOut}>
              <Button type="submit" variant="ghost" size="icon" aria-label="Sign out">
                <LogOut />
              </Button>
            </Form>
          </div>
        )}
      </aside>
      <main className="mx-auto w-full max-w-5xl px-6 py-10">{children}</main>
    </div>
  );
}
