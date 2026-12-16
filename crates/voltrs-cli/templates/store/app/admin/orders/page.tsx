import type { PageProps } from "@volt/api";
import Form from "volt-rs/form";
import Link from "volt-rs/link";
import { useSearchParams } from "volt-rs/navigation";

import { PageHeader } from "@/components/admin/page-header";
import { OrderStatusBadge, statusLabel } from "@/components/store/order-status";
import { Pagination } from "@/components/store/pagination";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { formatMoney } from "@/lib/money";
import { cn } from "@/lib/utils";
import { withQuery } from "@/lib/query";

export const metadata = { title: "Orders" };

export default function Orders({ data }: PageProps<"/admin/orders">) {
  const params = useSearchParams();
  const current = Object.fromEntries(params.entries());
  const active = params.get("status") ?? "";
  const { orders } = data;
  return (
    <div className="space-y-6">
      <PageHeader title="Orders" description={`${orders.total} orders`}>
        <Form action="/admin/orders" className="flex gap-2">
          {active && <input type="hidden" name="status" value={active} />}
          <Input name="q" defaultValue={params.get("q") ?? ""} placeholder="Number or email" className="w-56" />
          <Button type="submit" variant="outline">
            Search
          </Button>
        </Form>
      </PageHeader>
      <div className="flex flex-wrap gap-2 text-sm">
        {["", ...data.statuses].map((status) => (
          <Link
            key={status || "all"}
            href={withQuery("/admin/orders", current, { status })}
            className={cn("rounded-full border px-3 py-1 hover:bg-muted", active === status && "bg-primary text-primary-foreground hover:bg-primary")}
          >
            {status ? statusLabel(status as (typeof data.statuses)[number]) : "All"}
          </Link>
        ))}
      </div>
      <div className="rounded-lg border">
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Order</TableHead>
              <TableHead>Customer</TableHead>
              <TableHead>Status</TableHead>
              <TableHead>Placed</TableHead>
              <TableHead className="text-right">Total</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {orders.items.map((order) => (
              <TableRow key={order.id}>
                <TableCell>
                  <Link href={`/admin/orders/${order.id}`} className="font-medium hover:underline">
                    #{order.number}
                  </Link>
                </TableCell>
                <TableCell>
                  {order.address.name}
                  <span className="block text-xs text-muted-foreground">{order.email}</span>
                </TableCell>
                <TableCell>
                  <OrderStatusBadge status={order.status} />
                </TableCell>
                <TableCell className="text-muted-foreground">{new Date(order.createdAt * 1000).toLocaleString()}</TableCell>
                <TableCell className="text-right tabular-nums">{formatMoney(order.total, order.currency)}</TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
        {orders.items.length === 0 && <p className="p-8 text-center text-sm text-muted-foreground">No orders match.</p>}
      </div>
      <Pagination page={orders.page} pages={orders.pages} href={(page) => withQuery("/admin/orders", current, { page })} />
    </div>
  );
}
