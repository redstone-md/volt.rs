import { changeStatus, type PageProps } from "@volt/api";
import Form from "volt-rs/form";
import Link from "volt-rs/link";

import { StatusBadge, statuses } from "@/components/status-badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { formatMoney } from "@/lib/format";

export function generateMetadata({ data }: PageProps<"/orders/[id]">) {
  return { title: `Order #${data.id}` };
}

export default function OrderPage({ data: order }: PageProps<"/orders/[id]">) {
  return (
    <div className="max-w-xl space-y-6">
      <Link href="/orders" className="text-sm text-muted-foreground hover:text-foreground">
        ← Orders
      </Link>
      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-3">
            Order #{order.id} <StatusBadge status={order.status} />
          </CardTitle>
          <CardDescription>
            {order.customer} · {order.email} · day {order.day}
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <p className="text-3xl font-semibold tabular-nums">{formatMoney(order.amountCents)}</p>
          {/* Posts without JavaScript too; the Rust action revalidates the overview and the list. */}
          <Form action={changeStatus} className="flex flex-wrap gap-2">
            <input type="hidden" name="id" value={order.id} />
            {statuses.map((status) => (
              <Button
                key={status}
                type="submit"
                name="status"
                value={status}
                size="sm"
                variant={status === order.status ? "default" : "outline"}
                className="capitalize"
              >
                {status}
              </Button>
            ))}
          </Form>
        </CardContent>
      </Card>
    </div>
  );
}
