import type { PageProps } from "@volt/api";
import type { Metadata } from "volt-rs";

import { CatalogView } from "@/components/store/catalog-view";

export function generateMetadata({ data }: PageProps<"/catalog/[slug]">): Metadata {
  return { title: data.listing.category?.name ?? "Catalog" };
}

export default function Category({ data }: PageProps<"/catalog/[slug]">) {
  return <CatalogView listing={data.listing} currency={data.currency} title={data.listing.category?.name ?? "Catalog"} />;
}
