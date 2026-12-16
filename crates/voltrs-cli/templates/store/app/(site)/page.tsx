import type { PageProps } from "@volt/api";
import { ArrowRight, PackageCheck, RotateCcw, Truck } from "lucide-react";
import Link from "volt-rs/link";

import BlurText from "@/components/BlurText";
import ShinyText from "@/components/ShinyText";
import { ProductGrid } from "@/components/store/product-card";
import { Button } from "@/components/ui/button";

const perks = [
  { icon: Truck, title: "Free delivery", text: "On orders over $100" },
  { icon: PackageCheck, title: "Ships from two warehouses", text: "The nearest one with stock sends it" },
  { icon: RotateCcw, title: "30-day returns", text: "No questions asked" },
];

export default function Home({ data }: PageProps<"/">) {
  const brands = [...new Set(data.newest.map((p) => p.brand).filter(Boolean))];
  return (
    <div className="mx-auto w-full max-w-6xl space-y-24 px-6 pb-24">
      <section className="relative -mx-6 overflow-hidden rounded-b-[2.5rem] px-6 pt-20 pb-24 md:pt-28">
        <div
          aria-hidden
          className="absolute inset-0 -z-10 bg-[radial-gradient(60%_60%_at_20%_10%,oklch(0.9_0.08_280/.55),transparent),radial-gradient(50%_50%_at_90%_30%,oklch(0.92_0.09_160/.45),transparent)] dark:opacity-40"
        />
        <div className="mx-auto max-w-3xl space-y-8 text-center">
          <span className="inline-flex rounded-full border bg-background/70 px-3 py-1 text-xs backdrop-blur">
            <ShinyText text="New season · free delivery over $100" speed={3} />
          </span>
          <BlurText
            text="Everyday goods, made to last"
            animateBy="words"
            direction="top"
            className="justify-center text-5xl font-semibold tracking-tight md:text-7xl"
          />
          <p className="mx-auto max-w-xl text-lg text-muted-foreground">
            Apparel, footwear and things for home from small makers. Stock is live across our warehouses, so what you see is what ships.
          </p>
          <div className="flex justify-center gap-3">
            <Button asChild size="lg">
              <Link href="/catalog">
                Shop the catalog <ArrowRight />
              </Link>
            </Button>
            <Button asChild size="lg" variant="outline">
              <Link href="/catalog?sort=price_asc">Best prices</Link>
            </Button>
          </div>
        </div>
      </section>

      <section className="space-y-6">
        <h2 className="text-2xl font-semibold tracking-tight">Shop by category</h2>
        <div className="grid grid-cols-2 gap-4 md:grid-cols-4">
          {data.categories.slice(0, 4).map(({ category, children }) => (
            <Link
              key={category.id}
              href={`/catalog/${category.slug}`}
              className="group relative flex aspect-[4/5] flex-col justify-end overflow-hidden rounded-3xl bg-muted p-5"
            >
              <img
                src={category.image ?? `/media/placeholder/category-${category.slug}.svg`}
                alt=""
                className="absolute inset-0 size-full object-cover transition-transform duration-500 group-hover:scale-105"
              />
              <span className="absolute inset-x-0 bottom-0 h-1/2 bg-gradient-to-t from-black/70 to-transparent" />
              <span className="relative text-lg font-semibold text-white">{category.name}</span>
              <span className="relative text-sm text-white/75">{children.map((c) => c.category.name).join(" · ")}</span>
            </Link>
          ))}
        </div>
      </section>

      <section className="space-y-6">
        <div className="flex items-end justify-between">
          <h2 className="text-2xl font-semibold tracking-tight">New arrivals</h2>
          <Link href="/catalog" className="text-sm text-muted-foreground hover:text-foreground">
            View all
          </Link>
        </div>
        <ProductGrid products={data.newest} currency={data.currency} />
      </section>

      {brands.length > 0 && (
        <div className="flex flex-wrap items-center justify-center gap-x-16 gap-y-4 border-y py-8">
          {brands.map((brand) => (
            <Link key={brand} href={`/catalog?brand=${encodeURIComponent(brand)}`} className="text-2xl font-semibold tracking-tight text-muted-foreground hover:text-foreground">
              {brand}
            </Link>
          ))}
        </div>
      )}

      <section className="grid gap-6 md:grid-cols-3">
        {perks.map(({ icon: Icon, title, text }) => (
          <div key={title} className="flex gap-4 rounded-2xl border p-6">
            <Icon className="size-6 shrink-0" />
            <div>
              <p className="font-medium">{title}</p>
              <p className="text-sm text-muted-foreground">{text}</p>
            </div>
          </div>
        ))}
      </section>
    </div>
  );
}
