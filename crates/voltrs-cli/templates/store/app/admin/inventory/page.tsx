import type { MovementKind, PageProps } from "@volt/api";
import Form from "volt-rs/form";
import { useSearchParams } from "volt-rs/navigation";

import { PageHeader } from "@/components/admin/page-header";
import { Pagination } from "@/components/store/pagination";
import { Button } from "@/components/ui/button";
import { NativeSelect } from "@/components/ui/native-select";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { withQuery } from "@/lib/query";

export const metadata = { title: "Stock movements" };

const kinds: MovementKind[] = ["receipt", "adjustment", "reservation", "release", "shipment", "transfer_in", "transfer_out", "import"];

const signed = (value: number) => (value > 0 ? `+${value}` : value === 0 ? "" : String(value));

export default function Movements({ data }: PageProps<"/admin/inventory">) {
  const params = useSearchParams();
  const current = Object.fromEntries(params.entries());
  const names = new Map(data.warehouses.map((w) => [w.id, w.name]));
  const { movements } = data;
  return (
    <div className="space-y-6">
      <PageHeader title="Stock movements" description="Every change of stock, newest first.">
        <Form action="/admin/inventory" className="flex gap-2">
          <NativeSelect name="warehouse" defaultValue={params.get("warehouse") ?? ""} className="w-40">
            <option value="">All warehouses</option>
            {data.warehouses.map((w) => (
              <option key={w.id} value={w.id}>
                {w.name}
              </option>
            ))}
          </NativeSelect>
          <NativeSelect name="kind" defaultValue={params.get("kind") ?? ""} className="w-36">
            <option value="">All kinds</option>
            {kinds.map((kind) => (
              <option key={kind} value={kind}>
                {kind.replace("_", " ")}
              </option>
            ))}
          </NativeSelect>
          <Button type="submit" variant="outline">
            Filter
          </Button>
        </Form>
      </PageHeader>
      <div className="rounded-lg border">
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>When</TableHead>
              <TableHead>Kind</TableHead>
              <TableHead>SKU</TableHead>
              <TableHead>Warehouse</TableHead>
              <TableHead className="text-right">On hand</TableHead>
              <TableHead className="text-right">Reserved</TableHead>
              <TableHead>Note</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {movements.items.map(({ row, sku, title }) => (
              <TableRow key={row.id}>
                <TableCell className="text-muted-foreground">{new Date(row.createdAt * 1000).toLocaleString()}</TableCell>
                <TableCell className="capitalize">{row.kind.replace("_", " ")}</TableCell>
                <TableCell className="font-mono text-xs" title={title}>
                  {sku}
                </TableCell>
                <TableCell>{names.get(row.warehouseId) ?? "?"}</TableCell>
                <TableCell className="text-right tabular-nums">{signed(row.onHand)}</TableCell>
                <TableCell className="text-right tabular-nums">{signed(row.reserved)}</TableCell>
                <TableCell className="max-w-48 truncate text-muted-foreground">{row.orderId ? `order ${row.orderId.slice(-8).toUpperCase()}` : row.note}</TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
        {movements.items.length === 0 && <p className="p-8 text-center text-sm text-muted-foreground">No movements.</p>}
      </div>
      <Pagination page={movements.page} pages={movements.pages} href={(page) => withQuery("/admin/inventory", current, { page })} />
    </div>
  );
}
