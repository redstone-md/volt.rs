import { CreditCard, Gauge, LayoutDashboard, Settings, Users, UsersRound, type LucideIcon } from "lucide-react";

export interface NavLink {
  href: string;
  label: string;
  icon?: LucideIcon;
}

/** Links in the public header. */
export const siteLinks: NavLink[] = [
  { href: "/#features", label: "Features" },
  { href: "/pricing", label: "Pricing" },
  { href: "/#faq", label: "FAQ" },
];

/** Sidebar of signed-in pages. Billing lives on each team, under Teams. */
export const appLinks: NavLink[] = [
  { href: "/dashboard", label: "Dashboard", icon: LayoutDashboard },
  { href: "/teams", label: "Teams", icon: UsersRound },
  { href: "/settings", label: "Settings", icon: Settings },
];

/** Sidebar of the admin area, shown to admins only. */
export const adminLinks: NavLink[] = [
  { href: "/admin", label: "Overview", icon: Gauge },
  { href: "/admin/users", label: "Users", icon: Users },
];

/** Tabs of one team's pages. */
export const teamLinks = (slug: string): NavLink[] => [
  { href: `/teams/${slug}`, label: "Members", icon: Users },
  { href: `/teams/${slug}/billing`, label: "Billing", icon: CreditCard },
];
