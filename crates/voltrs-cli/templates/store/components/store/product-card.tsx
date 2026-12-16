import type { ProductCard as Card } from "@volt/api";
import Link from "volt-rs/link";

import SpotlightCard from "@/components/SpotlightCard";

import { Price } from "./price";

/** A product tile for grids. The spotlight follows the pointer; on touch screens it stays still. */
export function ProductCard({ product, currency }: { product: Card; currency: string }) {
  return (
    <Link href={`/products/${product.slug}`} className="group block focus-visible:outline-none">
      <SpotlightCard className="overflow-hidden rounded-2xl p-0 transition-transform duration-300 group-hover:-translate-y-1" spotlightSize={260} intensity={0.6}>
        <div className="aspect-[4/5] overflow-hidden bg-muted">
          {product.image && (
            <img
              src={product.image}
              alt={product.title}
              loading="lazy"
              className="size-full object-cover transition-transform duration-500 group-hover:scale-105"
            />
          )}
        </div>
        <div className="space-y-1 p-4">
          <p className="text-xs uppercase tracking-wide text-muted-foreground">{product.brand}</p>
          <h3 className="line-clamp-1 font-medium">{product.title}</h3>
          <Price price={product.price} compareAt={product.compareAtPrice} currency={currency} className="text-sm" />
        </div>
      </SpotlightCard>
    </Link>
  );
}

export function ProductGrid({ products, currency }: { products: Card[]; currency: string }) {
  if (products.length === 0) {
    return <p className="rounded-2xl border border-dashed p-12 text-center text-muted-foreground">Nothing matches these filters.</p>;
  }
  return (
    <div className="grid grid-cols-2 gap-4 md:grid-cols-3 xl:grid-cols-4">
      {products.map((product) => (
        <ProductCard key={product.id} product={product} currency={currency} />
      ))}
    </div>
  );
}
