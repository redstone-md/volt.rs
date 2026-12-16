import { Info, LayoutDashboard, ReceiptText } from "lucide-react";
import Link from "volt-rs/link";
import { usePathname } from "volt-rs/navigation";

import { cn } from "@/lib/utils";

const items = [
  { href: "/", label: "Overview", icon: LayoutDashboard },
  { href: "/orders", label: "Orders", icon: ReceiptText },
  { href: "/about", label: "About", icon: Info },
];

const isActive = (pathname: string, href: string) => (href === "/" ? pathname === "/" : pathname.startsWith(href));

/** Navigation of the app shell; collapses to a top bar on small screens. */
export function Sidebar() {
  const pathname = usePathname();
  return (
    <aside className="border-b bg-muted/40 md:min-h-screen md:w-56 md:border-r md:border-b-0">
      <div className="flex h-14 items-center px-4 font-semibold">⚡ {"{{name}}"}</div>
      <nav className="flex gap-1 overflow-x-auto px-2 pb-2 md:flex-col">
        {items.map(({ href, label, icon: Icon }) => (
          <Link
            key={href}
            href={href}
            className={cn(
              "flex items-center gap-2 rounded-md px-3 py-2 text-sm text-muted-foreground hover:bg-muted hover:text-foreground",
              isActive(pathname, href) && "bg-muted font-medium text-foreground",
            )}
          >
            <Icon className="size-4" /> {label}
          </Link>
        ))}
      </nav>
    </aside>
  );
}
