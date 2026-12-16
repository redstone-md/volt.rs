import type { PageProps } from "@volt/api";

import { OrderActions } from "@/components/admin/order-actions";
import { PageHeader } from "@/components/admin/page-header";
import { OrderStatusBadge } from "@/components/store/order-status";
import { OrderSummary } from "@/components/store/order-summary";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { formatMoney } from "@/lib/money";

export const metadata = { title: "Order" };

export default function AdminOrder({ data }: PageProps<"/admin/orders/[id]">) {
  const { order, next, warehouses } = data;
  const warehouse = (id: string) => warehouses.find((w) => w.id === id)?.name ?? "?";
  const address = order.address;
  return (
    <div className="space-y-6">
      <PageHeader title={`Order #${order.number}`} description={new Date(order.createdAt * 1000).toLocaleString()}>
        <OrderStatusBadge status={order.status} className="text-sm" />
      </PageHeader>
      <div className="grid gap-6 xl:grid-cols-[1fr_360px]">
        <div className="space-y-6">
          <OrderSummary order={order} />
          <Card>
            <CardHeader>
              <CardTitle>Fulfilment</CardTitle>
            </CardHeader>
            <CardContent className="space-y-1 text-sm">
              {order.lines.flatMap((line) =>
                line.allocations.map((a) => (
                  <p key={`${line.variantId}-${a.warehouseId}`}>
                    <span className="font-mono text-xs">{line.sku}</span> × {a.quantity} from <span className="font-medium">{warehouse(a.warehouseId)}</span>
                  </p>
                )),
              )}
            </CardContent>
          </Card>
        </div>
        <div className="space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>Next step</CardTitle>
            </CardHeader>
            <CardContent>
              <OrderActions id={order.id} next={next} />
            </CardContent>
          </Card>
          <Card>
            <CardHeader>
              <CardTitle>Customer</CardTitle>
            </CardHeader>
            <CardContent className="space-y-1 text-sm">
              <p className="font-medium">{address.name}</p>
              <p>{order.email}</p>
              {address.phone && <p>{address.phone}</p>}
              <p className="text-muted-foreground">
                {[address.line1, address.line2, [address.postalCode, address.city].filter(Boolean).join(" "), address.country].filter(Boolean).join(", ") ||
                  "Pickup"}
              </p>
              <p className="pt-2 text-muted-foreground">Delivery: {order.shippingMethod}</p>
            </CardContent>
          </Card>
          <Card>
            <CardHeader>
              <CardTitle>Payments</CardTitle>
            </CardHeader>
            <CardContent className="space-y-2 text-sm">
              {order.payments.map((payment) => (
                <div key={payment.reference} className="flex justify-between gap-2">
                  <span>
                    {payment.provider} <span className="text-muted-foreground">· {payment.status}</span>
                  </span>
                  <span className="tabular-nums">{formatMoney(payment.amount, order.currency)}</span>
                </div>
              ))}
            </CardContent>
          </Card>
        </div>
      </div>
    </div>
  );
}
