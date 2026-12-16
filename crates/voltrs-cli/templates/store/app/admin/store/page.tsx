import type { PageProps } from "@volt/api";
import Link from "volt-rs/link";

import { PageHeader } from "@/components/admin/page-header";
import { RevenueChart } from "@/components/admin/revenue-chart";
import { StatCard } from "@/components/admin/stat-card";
import { OrderStatusBadge } from "@/components/store/order-status";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { currencySymbol, formatMoney } from "@/lib/money";

export const metadata = { title: "Store overview" };

export default function StoreOverview({ data }: PageProps<"/admin/store">) {
  const money = (minor: { minor: number }) => formatMoney(minor, data.currency);
  return (
    <div className="space-y-6">
      <PageHeader title="Store overview" description="Paid and shipped orders of the last 30 days." />
      <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
        <StatCard label="Revenue" value={data.revenue.minor / 100} decimals={2} prefix={currencySymbol(data.currency)} />
        <StatCard label="Orders" value={data.orders} />
        <StatCard label="Average order" value={data.averageOrder.minor / 100} decimals={2} prefix={currencySymbol(data.currency)} />
        <StatCard label="Awaiting payment" value={data.pending} hint="Unpaid online orders are cancelled automatically" />
      </div>
      <Card>
        <CardHeader>
          <CardTitle>Revenue per day</CardTitle>
        </CardHeader>
        <CardContent>
          <RevenueChart days={data.days} currency={data.currency} />
        </CardContent>
      </Card>
      <div className="grid gap-6 xl:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle>Latest orders</CardTitle>
          </CardHeader>
          <CardContent className="divide-y">
            {data.recent.map((order) => (
              <Link key={order.id} href={`/admin/orders/${order.id}`} className="flex items-center gap-3 py-2 text-sm hover:bg-muted/40">
                <span className="font-medium">#{order.number}</span>
                <OrderStatusBadge status={order.status} />
                <span className="truncate text-muted-foreground">{order.email}</span>
                <span className="ml-auto tabular-nums">{money(order.total)}</span>
              </Link>
            ))}
            {data.recent.length === 0 && <p className="py-6 text-center text-sm text-muted-foreground">No orders yet.</p>}
          </CardContent>
        </Card>
        <Card>
          <CardHeader>
            <CardTitle>Low stock</CardTitle>
          </CardHeader>
          <CardContent className="divide-y">
            {data.lowStock.map((row) => (
              <Link key={`${row.sku}-${row.warehouse}`} href={`/admin/products/${row.productId}`} className="flex items-center gap-3 py-2 text-sm hover:bg-muted/40">
                <span className="font-mono text-xs">{row.sku}</span>
                <span className="truncate">{row.title}</span>
                <span className="text-muted-foreground">{row.warehouse}</span>
                <span className={`ml-auto tabular-nums ${row.available === 0 ? "text-destructive" : ""}`}>{row.available}</span>
              </Link>
            ))}
            {data.lowStock.length === 0 && <p className="py-6 text-center text-sm text-muted-foreground">Everything is stocked.</p>}
          </CardContent>
        </Card>
      </div>
    </div>
  );
}
