import type { PageProps } from "@volt/api";
import { Plus } from "lucide-react";
import Form from "volt-rs/form";
import Link from "volt-rs/link";
import { useSearchParams } from "volt-rs/navigation";

import { PageHeader } from "@/components/admin/page-header";
import { Pagination } from "@/components/store/pagination";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { NativeSelect } from "@/components/ui/native-select";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { formatMoney } from "@/lib/money";
import { withQuery } from "@/lib/query";

export const metadata = { title: "Products" };

export default function Products({ data }: PageProps<"/admin/products">) {
  const params = useSearchParams();
  const current = Object.fromEntries(params.entries());
  const { products } = data;
  return (
    <div className="space-y-6">
      <PageHeader title="Products" description={`${products.total} products`}>
        <Form action="/admin/products" className="flex gap-2">
          <Input name="q" defaultValue={params.get("q") ?? ""} placeholder="Title, brand or SKU" className="w-56" />
          <NativeSelect name="status" defaultValue={params.get("status") ?? ""} className="w-32">
            <option value="">Any status</option>
            <option value="active">Active</option>
            <option value="draft">Draft</option>
            <option value="archived">Archived</option>
          </NativeSelect>
          <Button type="submit" variant="outline">
            Filter
          </Button>
        </Form>
        <Button asChild>
          <Link href="/admin/products/new">
            <Plus /> New product
          </Link>
        </Button>
      </PageHeader>
      <div className="rounded-lg border">
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Product</TableHead>
              <TableHead>Brand</TableHead>
              <TableHead>Status</TableHead>
              <TableHead className="text-right">Price from</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {products.items.map((product) => (
              <TableRow key={product.id}>
                <TableCell>
                  <Link href={`/admin/products/${product.id}`} className="flex items-center gap-3 font-medium hover:underline">
                    <span className="size-9 overflow-hidden rounded-md bg-muted">{product.image && <img src={product.image} alt="" className="size-full object-cover" />}</span>
                    {product.title}
                  </Link>
                </TableCell>
                <TableCell className="text-muted-foreground">{product.brand}</TableCell>
                <TableCell>
                  <Badge variant={product.status === "active" ? "default" : "secondary"} className="capitalize">
                    {product.status}
                  </Badge>
                </TableCell>
                <TableCell className="text-right tabular-nums">{formatMoney(product.price, data.currency)}</TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
        {products.items.length === 0 && <p className="p-8 text-center text-sm text-muted-foreground">No products match.</p>}
      </div>
      <Pagination page={products.page} pages={products.pages} href={(page) => withQuery("/admin/products", current, { page })} />
    </div>
  );
}
