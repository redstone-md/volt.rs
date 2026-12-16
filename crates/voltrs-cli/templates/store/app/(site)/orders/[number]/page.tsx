import type { PageProps } from "@volt/api";
import { CircleCheck } from "lucide-react";
import Link from "volt-rs/link";

import { OrderProgress } from "@/components/store/order-status";
import { OrderSummary } from "@/components/store/order-summary";

export const metadata = { title: "Order" };

export default function OrderPage({ data: order }: PageProps<"/orders/[number]">) {
  const address = order.address;
  return (
    <div className="mx-auto w-full max-w-3xl space-y-10 px-6 py-10">
      <div className="space-y-3 text-center">
        <CircleCheck className="mx-auto size-10 text-emerald-500" />
        <h1 className="text-3xl font-semibold tracking-tight">Order {order.number}</h1>
        <p className="text-muted-foreground">
          {order.status === "pending_payment" && order.paymentProvider !== "cod"
            ? "We are waiting for the payment confirmation. This page updates when it arrives."
            : `A confirmation goes to ${order.email}.`}
        </p>
      </div>
      <OrderProgress status={order.status} />
      <OrderSummary order={order} />
      <div className="grid gap-6 rounded-2xl border p-6 text-sm sm:grid-cols-2">
        <div>
          <p className="mb-1 font-medium">Delivery</p>
          <p className="text-muted-foreground">
            {[address.name, address.line1, address.line2, [address.postalCode, address.city].filter(Boolean).join(" "), address.country]
              .filter(Boolean)
              .join(", ")}
          </p>
        </div>
        <div>
          <p className="mb-1 font-medium">Payment</p>
          <p className="text-muted-foreground">{order.paymentProvider === "cod" ? "Cash on delivery" : order.paymentProvider}</p>
        </div>
      </div>
      <p className="text-center text-sm">
        <Link href="/catalog" className="underline">
          Continue shopping
        </Link>
      </p>
    </div>
  );
}
