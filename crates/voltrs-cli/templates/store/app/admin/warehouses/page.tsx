import type { PageProps } from "@volt/api";
import Link from "volt-rs/link";

import { PageHeader } from "@/components/admin/page-header";
import { WarehouseForm } from "@/components/admin/warehouse-form";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

export const metadata = { title: "Warehouses" };

export default function Warehouses({ data }: PageProps<"/admin/warehouses">) {
  return (
    <div className="space-y-6">
      <PageHeader title="Warehouses" description="Orders take stock from active warehouses, lowest priority number first, and split across them when needed." />
      <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
        {data.warehouses.map(({ warehouse, skus, onHand, reserved }) => (
          <Link key={warehouse.id} href={`/admin/warehouses/${warehouse.id}`}>
            <Card className="h-full gap-3 transition-colors hover:border-foreground/30">
              <CardHeader>
                <CardTitle className="flex items-center gap-2">
                  {warehouse.name}
                  <Badge variant="outline" className="font-mono">{warehouse.code}</Badge>
                  {!warehouse.active && <Badge variant="secondary">Paused</Badge>}
                </CardTitle>
                <p className="text-sm text-muted-foreground">{warehouse.address || "No address"} · priority {warehouse.priority}</p>
              </CardHeader>
              <CardContent className="grid grid-cols-3 gap-2 text-sm">
                <Figure label="SKUs" value={skus} />
                <Figure label="On hand" value={onHand} />
                <Figure label="Reserved" value={reserved} />
              </CardContent>
            </Card>
          </Link>
        ))}
      </div>
      <Card>
        <CardHeader>
          <CardTitle>Add a warehouse</CardTitle>
        </CardHeader>
        <CardContent>
          <WarehouseForm />
        </CardContent>
      </Card>
    </div>
  );
}

function Figure({ label, value }: { label: string; value: number }) {
  return (
    <div>
      <p className="text-xs text-muted-foreground">{label}</p>
      <p className="text-lg font-semibold tabular-nums">{value}</p>
    </div>
  );
}
