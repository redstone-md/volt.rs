import type { PageProps } from "@volt/api";
import { ShoppingBag } from "lucide-react";
import Link from "volt-rs/link";

import { CartLines } from "@/components/store/cart-lines";
import { Button } from "@/components/ui/button";
import { formatMoney } from "@/lib/money";

export const metadata = { title: "Cart" };

export default function Cart({ data }: PageProps<"/cart">) {
  const { cart, currency } = data;
  if (cart.lines.length === 0) {
    return (
      <div className="mx-auto max-w-md space-y-6 px-6 py-20 text-center">
        <ShoppingBag className="mx-auto size-10 text-muted-foreground" />
        <h1 className="text-2xl font-semibold">Your cart is empty</h1>
        <Button asChild>
          <Link href="/catalog">Browse the catalog</Link>
        </Button>
      </div>
    );
  }
  return (
    <div className="mx-auto w-full max-w-6xl px-6 py-10 space-y-8">
      <h1 className="text-3xl font-semibold tracking-tight">Cart</h1>
      <div className="grid gap-10 lg:grid-cols-[1fr_340px]">
        <CartLines lines={cart.lines} currency={currency} />
        <aside className="h-fit space-y-4 rounded-2xl border bg-muted/30 p-6">
          <div className="flex justify-between text-lg font-semibold">
            <span>Subtotal</span>
            <span className="tabular-nums">{formatMoney(cart.subtotal, currency)}</span>
          </div>
          <p className="text-sm text-muted-foreground">Delivery is calculated at checkout.</p>
          {cart.short && <p className="text-sm text-destructive">Lower the quantities marked above to continue.</p>}
          <Button asChild size="lg" className={cart.short ? "pointer-events-none w-full opacity-50" : "w-full"}>
            <Link href="/checkout">Checkout</Link>
          </Button>
        </aside>
      </div>
    </div>
  );
}
