import type { PageProps } from "@volt/api";
import Link from "volt-rs/link";

import { OrderStatusBadge } from "@/components/store/order-status";
import { Pagination } from "@/components/store/pagination";
import { formatMoney } from "@/lib/money";

export const metadata = { title: "My orders" };

export default function AccountOrders({ data }: PageProps<"/account/orders">) {
  return (
    <div className="mx-auto max-w-3xl space-y-8">
      <h1 className="text-3xl font-semibold tracking-tight">My orders</h1>
      {data.items.length === 0 ? (
        <p className="rounded-2xl border border-dashed p-12 text-center text-muted-foreground">
          No orders yet. <Link href="/catalog" className="underline">Start shopping</Link>
        </p>
      ) : (
        <ul className="divide-y rounded-2xl border">
          {data.items.map((order) => (
            <li key={order.id}>
              <Link href={`/orders/${order.number}`} className="flex items-center gap-4 p-4 hover:bg-muted/40">
                <span className="font-medium">#{order.number}</span>
                <OrderStatusBadge status={order.status} />
                <span className="ml-auto text-sm text-muted-foreground">{new Date(order.createdAt * 1000).toLocaleDateString()}</span>
                <span className="w-24 text-right tabular-nums">{formatMoney(order.total, order.currency)}</span>
              </Link>
            </li>
          ))}
        </ul>
      )}
      <Pagination page={data.page} pages={data.pages} href={(page) => `/account/orders?page=${page}`} />
    </div>
  );
}
