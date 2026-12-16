import type { PageProps } from "@volt/api";

import { CategoryManager } from "@/components/admin/category-manager";
import { PageHeader } from "@/components/admin/page-header";

export const metadata = { title: "Categories" };

export default function Categories({ data }: PageProps<"/admin/categories">) {
  return (
    <div className="space-y-6">
      <PageHeader title="Categories" description="A category shows the products of its subcategories too." />
      <CategoryManager tree={data.tree} categories={data.categories} />
    </div>
  );
}
