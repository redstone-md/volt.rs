import type { PageProps } from "@volt/api";
import Link from "volt-rs/link";

import { PageHeader } from "@/components/admin/page-header";
import { ProductForm } from "@/components/admin/product-form";
import { StockForm } from "@/components/admin/stock-form";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";

export const metadata = { title: "Product" };

export default function ProductEditor({ data }: PageProps<"/admin/products/[id]">) {
  const { product, warehouses, stock } = data;
  const level = (variantId: string, warehouseId: string) => stock.find((s) => s.variantId === variantId && s.warehouseId === warehouseId);
  return (
    <div className="space-y-6">
      <PageHeader title={product?.title ?? "New product"}>
        {product && (
          <Button asChild variant="outline">
            <Link href={`/products/${product.slug}`}>View in store</Link>
          </Button>
        )}
      </PageHeader>
      {/* The key remounts the form after a save, so it shows what the server stored. */}
      <ProductForm key={JSON.stringify(product)} product={product ?? null} categories={data.categories} />
      {product && (
        <Card>
          <CardHeader>
            <CardTitle>Stock by warehouse</CardTitle>
          </CardHeader>
          <CardContent>
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>Variant</TableHead>
                  <TableHead>Warehouse</TableHead>
                  <TableHead className="text-right">On hand</TableHead>
                  <TableHead className="text-right">Reserved</TableHead>
                  <TableHead>Change</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {product.variants.flatMap((variant) =>
                  warehouses.map((warehouse) => {
                    const row = level(variant.id, warehouse.id);
                    return (
                      <TableRow key={`${variant.id}-${warehouse.id}`}>
                        <TableCell className="font-mono text-xs">{variant.sku}</TableCell>
                        <TableCell>{warehouse.name}</TableCell>
                        <TableCell className="text-right tabular-nums">{row?.onHand ?? 0}</TableCell>
                        <TableCell className="text-right tabular-nums text-muted-foreground">{row?.reserved ?? 0}</TableCell>
                        <TableCell>
                          <StockForm variantId={variant.id} productId={product.id} warehouseId={warehouse.id} warehouses={warehouses} />
                        </TableCell>
                      </TableRow>
                    );
                  }),
                )}
              </TableBody>
            </Table>
          </CardContent>
        </Card>
      )}
    </div>
  );
}
