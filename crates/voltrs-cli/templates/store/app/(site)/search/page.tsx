import type { PageProps } from "@volt/api";
import { useSearchParams } from "volt-rs/navigation";

import { CatalogView } from "@/components/store/catalog-view";

export const metadata = { title: "Search" };

export default function Search({ data }: PageProps<"/search">) {
  const query = useSearchParams().get("q") ?? "";
  return <CatalogView listing={data.listing} currency={data.currency} title={query ? `Results for “${query}”` : "Search"} />;
}
