import type { PageProps } from "@volt/api";
import Link from "volt-rs/link";

import { RevenueChart } from "@/components/revenue-chart";
import { StatusBadge } from "@/components/status-badge";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { formatMoney, formatPercent } from "@/lib/format";

export const metadata = { title: "Overview" };

export default function Overview({ data }: PageProps<"/">) {
  const stats = [
    { label: "Revenue", value: formatMoney(data.revenueCents) },
    { label: "Orders", value: String(data.orders) },
    { label: "Pending", value: String(data.pending) },
    { label: "Refund rate", value: formatPercent(data.refundRate) },
  ];
  return (
    <div className="space-y-6">
      <h1 className="text-2xl font-bold tracking-tight">Overview</h1>
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        {stats.map((stat) => (
          <Card key={stat.label}>
            <CardHeader>
              <CardDescription>{stat.label}</CardDescription>
              <CardTitle className="text-2xl">{stat.value}</CardTitle>
            </CardHeader>
          </Card>
        ))}
      </div>
      <Card>
        <CardHeader>
          <CardTitle>Revenue this month</CardTitle>
          <CardDescription>Refunded orders are left out.</CardDescription>
        </CardHeader>
        <CardContent>
          <RevenueChart daily={data.daily} />
        </CardContent>
      </Card>
      <Card>
        <CardHeader>
          <CardTitle>Recent orders</CardTitle>
        </CardHeader>
        <CardContent>
          <ul className="divide-y text-sm">
            {data.recent.map((order) => (
              <li key={order.id} className="flex items-center justify-between gap-4 py-2">
                <Link href={`/orders/${order.id}`} className="hover:underline">
                  #{order.id} · {order.customer}
                </Link>
                <span className="flex items-center gap-3">
                  <StatusBadge status={order.status} />
                  {formatMoney(order.amountCents)}
                </span>
              </li>
            ))}
          </ul>
        </CardContent>
      </Card>
    </div>
  );
}
