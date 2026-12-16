import Link from "volt-rs/link";

import { Button } from "@/components/ui/button";

/** Previous and next links; `href` builds the URL of a page number. */
export function Pagination({ page, pages, href }: { page: number; pages: number; href: (page: number) => string }) {
  if (pages <= 1) return null;
  return (
    <nav className="flex items-center justify-center gap-3 text-sm" aria-label="Pagination">
      <Button asChild variant="outline" size="sm" className={page <= 1 ? "pointer-events-none opacity-50" : ""}>
        <Link href={href(Math.max(1, page - 1))}>Previous</Link>
      </Button>
      <span className="tabular-nums text-muted-foreground">
        {page} / {pages}
      </span>
      <Button asChild variant="outline" size="sm" className={page >= pages ? "pointer-events-none opacity-50" : ""}>
        <Link href={href(Math.min(pages, page + 1))}>Next</Link>
      </Button>
    </nav>
  );
}
