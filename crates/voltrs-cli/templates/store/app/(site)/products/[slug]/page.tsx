import type { PageProps } from "@volt/api";
import type { Metadata } from "volt-rs";

import { AddToCart } from "@/components/store/add-to-cart";
import { Breadcrumbs } from "@/components/store/breadcrumbs";
import { ProductGallery } from "@/components/store/product-gallery";
import { ProductGrid } from "@/components/store/product-card";

export function generateMetadata({ data }: PageProps<"/products/[slug]">): Metadata {
  const { product } = data;
  return { title: product.title, description: product.description.slice(0, 160), openGraph: { images: product.images.slice(0, 1) } };
}

export default function Product({ data }: PageProps<"/products/[slug]">) {
  const { product } = data;
  return (
    <div className="mx-auto w-full max-w-6xl px-6 py-10 space-y-20">
      <div className="space-y-6">
        <Breadcrumbs trail={data.breadcrumbs} current={product.title} />
        <div className="grid gap-10 lg:grid-cols-2">
          <ProductGallery images={product.images} title={product.title} />
          <div className="space-y-8 lg:pt-4">
            <div className="space-y-2">
              <p className="text-sm uppercase tracking-wide text-muted-foreground">{product.brand}</p>
              <h1 className="text-4xl font-semibold tracking-tight">{product.title}</h1>
            </div>
            <AddToCart variants={product.variants} stock={data.stock} currency={data.currency} />
            <p className="leading-relaxed text-muted-foreground">{product.description}</p>
            {product.attributes.length > 0 && (
              <dl className="divide-y rounded-2xl border text-sm">
                {product.attributes.map((attribute) => (
                  <div key={attribute.name} className="flex justify-between gap-4 px-4 py-3">
                    <dt className="text-muted-foreground">{attribute.name}</dt>
                    <dd className="text-right">{attribute.value}</dd>
                  </div>
                ))}
              </dl>
            )}
          </div>
        </div>
      </div>
      {data.related.length > 0 && (
        <section className="space-y-6">
          <h2 className="text-2xl font-semibold tracking-tight">You may also like</h2>
          <ProductGrid products={data.related} currency={data.currency} />
        </section>
      )}
    </div>
  );
}
