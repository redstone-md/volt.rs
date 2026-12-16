import type { Category } from "@volt/api";
import { ChevronRight } from "lucide-react";
import Link from "volt-rs/link";

export function Breadcrumbs({ trail, current }: { trail: Category[]; current?: string }) {
  return (
    <nav aria-label="Breadcrumb" className="flex flex-wrap items-center gap-1 text-sm text-muted-foreground">
      <Link href="/catalog" className="hover:text-foreground">
        Catalog
      </Link>
      {trail.map((category) => (
        <span key={category.id} className="flex items-center gap-1">
          <ChevronRight className="size-3.5" />
          <Link href={`/catalog/${category.slug}`} className="hover:text-foreground">
            {category.name}
          </Link>
        </span>
      ))}
      {current && (
        <span className="flex items-center gap-1 text-foreground">
          <ChevronRight className="size-3.5" />
          {current}
        </span>
      )}
    </nav>
  );
}
