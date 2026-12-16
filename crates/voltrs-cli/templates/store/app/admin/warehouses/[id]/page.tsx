import type { PageProps } from "@volt/api";
import Link from "volt-rs/link";

import { PageHeader } from "@/components/admin/page-header";
import { StockForm } from "@/components/admin/stock-form";
import { WarehouseForm } from "@/components/admin/warehouse-form";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";

export const metadata = { title: "Warehouse" };

export default function WarehousePage({ data }: PageProps<"/admin/warehouses/[id]">) {
  const { warehouse, levels, warehouses } = data;
  return (
    <div className="space-y-6">
      <PageHeader title={warehouse.name} description={`${warehouse.code} · ${warehouse.address || "no address"}`}>
        <Button asChild variant="outline">
          <Link href={`/admin/inventory?warehouse=${warehouse.id}`}>Movements</Link>
        </Button>
      </PageHeader>
      <Card>
        <CardHeader>
          <CardTitle>Stock</CardTitle>
        </CardHeader>
        <CardContent>
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>SKU</TableHead>
                <TableHead>Product</TableHead>
                <TableHead className="text-right">On hand</TableHead>
                <TableHead className="text-right">Reserved</TableHead>
                <TableHead className="text-right">Available</TableHead>
                <TableHead>Change</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {levels.map(({ row, sku, title, productId }) => (
                <TableRow key={row.variantId}>
                  <TableCell className="font-mono text-xs">{sku}</TableCell>
                  <TableCell>
                    <Link href={`/admin/products/${productId}`} className="hover:underline">
                      {title}
                    </Link>
                  </TableCell>
                  <TableCell className="text-right tabular-nums">{row.onHand}</TableCell>
                  <TableCell className="text-right tabular-nums text-muted-foreground">{row.reserved}</TableCell>
                  <TableCell className="text-right font-medium tabular-nums">{Math.max(0, row.onHand - row.reserved)}</TableCell>
                  <TableCell>
                    <StockForm variantId={row.variantId} productId={row.productId} warehouseId={warehouse.id} warehouses={warehouses} />
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
          {levels.length === 0 && <p className="py-6 text-center text-sm text-muted-foreground">No stock here yet. Receive stock from a product page.</p>}
        </CardContent>
      </Card>
      <Card>
        <CardHeader>
          <CardTitle>Settings</CardTitle>
        </CardHeader>
        <CardContent>
          <WarehouseForm warehouse={warehouse} />
        </CardContent>
      </Card>
    </div>
  );
}
