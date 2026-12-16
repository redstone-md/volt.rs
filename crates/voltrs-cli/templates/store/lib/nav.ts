import {
  Boxes,
  FolderTree,
  Gauge,
  LayoutDashboard,
  Package,
  ReceiptText,
  RefreshCw,
  Settings,
  ShoppingBag,
  Store,
  Users,
  Warehouse,
  type LucideIcon,
} from "lucide-react";

export interface NavLink {
  href: string;
  label: string;
  icon?: LucideIcon;
}

/** Links in the public header. */
export const siteLinks: NavLink[] = [
  { href: "/catalog", label: "Catalog" },
];

/** Sidebar of signed-in pages. */
export const appLinks: NavLink[] = [
  { href: "/dashboard", label: "Dashboard", icon: LayoutDashboard },
  { href: "/account/orders", label: "My orders", icon: ShoppingBag },
  { href: "/settings", label: "Settings", icon: Settings },
];

/** Sidebar of the admin area, shown to admins only. */
export const adminLinks: NavLink[] = [
  { href: "/admin", label: "Overview", icon: Gauge },
  { href: "/admin/store", label: "Store", icon: Store },
  { href: "/admin/orders", label: "Orders", icon: ReceiptText },
  { href: "/admin/products", label: "Products", icon: Package },
  { href: "/admin/categories", label: "Categories", icon: FolderTree },
  { href: "/admin/inventory", label: "Inventory", icon: Boxes },
  { href: "/admin/warehouses", label: "Warehouses", icon: Warehouse },
  { href: "/admin/exchange", label: "Exchange", icon: RefreshCw },
  { href: "/admin/users", label: "Users", icon: Users },
];
