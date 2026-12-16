import type { PageProps } from "@volt/api";

import { CheckoutForm } from "@/components/store/checkout-form";

export const metadata = { title: "Checkout" };

export default function Checkout({ data }: PageProps<"/checkout">) {
  return (
    <div className="mx-auto w-full max-w-6xl px-6 py-10 space-y-8">
      <h1 className="text-3xl font-semibold tracking-tight">Checkout</h1>
      <CheckoutForm {...data} />
    </div>
  );
}
