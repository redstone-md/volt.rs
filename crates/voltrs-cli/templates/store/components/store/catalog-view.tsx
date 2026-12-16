import type { Listing } from "@volt/api";
import { usePathname, useSearchParams } from "volt-rs/navigation";

import { withQuery } from "@/lib/query";

import { Breadcrumbs } from "./breadcrumbs";
import { CatalogFilters } from "./catalog-filters";
import { CategoryNav } from "./category-nav";
import { Pagination } from "./pagination";
import { ProductGrid } from "./product-card";

/** The shared body of `/catalog`, `/catalog/[slug]` and `/search`. */
export function CatalogView({ listing, currency, title }: { listing: Listing; currency: string; title: string }) {
  const pathname = usePathname();
  const params = useSearchParams();
  const current = Object.fromEntries(params.entries());
  // A GET form sends one `brand` per checkbox; the loader reads a comma-separated list.
  if (params.getAll("brand").length > 1) current.brand = params.getAll("brand").join(",");
  const { products } = listing;
  return (
    <div className="mx-auto w-full max-w-6xl space-y-8 px-6 py-10">
      <div className="space-y-3">
        <Breadcrumbs trail={listing.breadcrumbs.slice(0, -1)} current={listing.category?.name} />
        <div className="flex flex-wrap items-end justify-between gap-2">
          <h1 className="text-3xl font-semibold tracking-tight md:text-4xl">{title}</h1>
          <p className="text-sm text-muted-foreground">{products.total} products</p>
        </div>
        {listing.category?.description && <p className="max-w-2xl text-muted-foreground">{listing.category.description}</p>}
      </div>
      <div className="grid gap-10 lg:grid-cols-[220px_1fr]">
        <aside className="space-y-8">
          <CategoryNav tree={listing.tree} active={listing.category?.slug} />
          <CatalogFilters brands={listing.brands} />
        </aside>
        <div className="space-y-8">
          <ProductGrid products={products.items} currency={currency} />
          <Pagination page={products.page} pages={products.pages} href={(page) => withQuery(pathname, current, { page })} />
        </div>
      </div>
    </div>
  );
}
