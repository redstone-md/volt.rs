import type { PageProps } from "@volt/api";

import { CatalogView } from "@/components/store/catalog-view";

export const metadata = { title: "Catalog" };

export default function Catalog({ data }: PageProps<"/catalog">) {
  return <CatalogView listing={data.listing} currency={data.currency} title="All products" />;
}
