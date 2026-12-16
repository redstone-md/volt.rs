import { Gauge, LayoutDashboard, Settings, Users, type LucideIcon } from "lucide-react";

export interface NavLink {
  href: string;
  label: string;
  icon?: LucideIcon;
}

/** Links in the public header. Templates built on this one replace this file to add theirs. */
export const siteLinks: NavLink[] = [
  { href: "/#features", label: "Features" },
  { href: "/#stack", label: "Stack" },
];

/** Sidebar of signed-in pages. */
export const appLinks: NavLink[] = [
  { href: "/dashboard", label: "Dashboard", icon: LayoutDashboard },
  { href: "/settings", label: "Settings", icon: Settings },
];

/** Sidebar of the admin area, shown to admins only. */
export const adminLinks: NavLink[] = [
  { href: "/admin", label: "Overview", icon: Gauge },
  { href: "/admin/users", label: "Users", icon: Users },
];
