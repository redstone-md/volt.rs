import type { PageProps, Status } from "@volt/api";
import Form from "volt-rs/form";
import Link from "volt-rs/link";

import { StatusBadge, statuses } from "@/components/status-badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { formatMoney } from "@/lib/format";

export const metadata = { title: "Orders" };

/** `/orders` with the current filters and the given changes. */
function href(current: { status?: Status | null; query: string; page: number }, changes: Record<string, string | number>) {
  const params = new URLSearchParams();
  if (current.status) params.set("status", current.status);
  if (current.query) params.set("q", current.query);
  params.set("page", String(current.page));
  for (const [key, value] of Object.entries(changes)) {
    if (value === "") params.delete(key);
    else params.set(key, String(value));
  }
  return `/orders?${params}`;
}

export default function Orders({ data }: PageProps<"/orders">) {
  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <h1 className="text-2xl font-bold tracking-tight">Orders</h1>
        {/* A GET form with a URL action navigates on the client, like next/form. */}
        <Form action="/orders" className="flex gap-2">
          {data.status && <input type="hidden" name="status" value={data.status} />}
          <Input name="q" defaultValue={data.query} placeholder="Search customers" className="w-56" />
          <Button type="submit" variant="outline">
            Search
          </Button>
        </Form>
      </div>
      <div className="flex flex-wrap gap-2 text-sm">
        {[null, ...statuses].map((status) => (
          <Link
            key={status ?? "all"}
            href={href(data, { status: status ?? "", page: 1 })}
            className={`rounded-full border px-3 py-1 capitalize ${data.status === status ? "bg-primary text-primary-foreground" : "hover:bg-muted"}`}
          >
            {status ?? "all"}
          </Link>
        ))}
      </div>
      <div className="overflow-x-auto rounded-md border">
        <table className="w-full text-left text-sm">
          <thead className="border-b bg-muted/50 text-muted-foreground">
            <tr>
              <th className="px-4 py-2 font-medium">Order</th>
              <th className="px-4 py-2 font-medium">Customer</th>
              <th className="px-4 py-2 font-medium">Status</th>
              <th className="px-4 py-2 text-right font-medium">Amount</th>
            </tr>
          </thead>
          <tbody className="divide-y">
            {data.orders.map((order) => (
              <tr key={order.id} className="hover:bg-muted/30">
                <td className="px-4 py-2">
                  <Link href={`/orders/${order.id}`} className="font-medium hover:underline">
                    #{order.id}
                  </Link>
                </td>
                <td className="px-4 py-2">
                  {order.customer}
                  <span className="block text-xs text-muted-foreground">{order.email}</span>
                </td>
                <td className="px-4 py-2">
                  <StatusBadge status={order.status} />
                </td>
                <td className="px-4 py-2 text-right tabular-nums">{formatMoney(order.amountCents)}</td>
              </tr>
            ))}
          </tbody>
        </table>
        {data.orders.length === 0 && <p className="p-6 text-center text-sm text-muted-foreground">No orders match.</p>}
      </div>
      <div className="flex items-center justify-between text-sm text-muted-foreground">
        <span>
          {data.total} orders · page {data.page} of {data.pages}
        </span>
        <span className="flex gap-2">
          <Button asChild variant="outline" size="sm">
            <Link href={href(data, { page: Math.max(1, data.page - 1) })}>Previous</Link>
          </Button>
          <Button asChild variant="outline" size="sm">
            <Link href={href(data, { page: Math.min(data.pages, data.page + 1) })}>Next</Link>
          </Button>
        </span>
      </div>
    </div>
  );
}
