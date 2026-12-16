import type { CartView, PaymentMethod, ShippingMethod } from "@volt/api";
import { placeOrder } from "@volt/api";
import { useState } from "react";
import { useActionState } from "volt-rs/actions";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { formatMoney } from "@/lib/money";
import { cn } from "@/lib/utils";

interface CheckoutFormProps {
  cart: CartView;
  shippingMethods: ShippingMethod[];
  paymentMethods: PaymentMethod[];
  currency: string;
  email: string;
  name: string;
}

/** The checkout form. It posts without JavaScript too; Rust validation errors show next to their fields. */
export function CheckoutForm({ cart, shippingMethods, paymentMethods, currency, email, name }: CheckoutFormProps) {
  const [, dispatch, pending, error] = useActionState(placeOrder, null);
  const [shippingId, setShippingId] = useState(shippingMethods[0]?.id ?? "");
  const shipping = shippingMethods.find((m) => m.id === shippingId);
  const shippingCost = shipping && shipping.freeFrom && cart.subtotal.minor >= shipping.freeFrom.minor ? 0 : (shipping?.price.minor ?? 0);
  const errors = error?.fieldErrors ?? {};
  const field = (id: string, label: string, props: React.ComponentProps<typeof Input> = {}) => (
    <Label key={id}>
      {label}
      <Input name={id} aria-invalid={Boolean(errors[id])} {...props} />
      {errors[id]?.map((message) => (
        <span key={message} className="text-xs font-normal text-destructive">
          {message}
        </span>
      ))}
    </Label>
  );
  return (
    <form action={dispatch as (data: FormData) => void} className="grid gap-10 lg:grid-cols-[1fr_380px]">
      <div className="space-y-10">
        <Section title="Contact">
          {field("email", "Email", { type: "email", autoComplete: "email", defaultValue: email, required: true })}
          {field("phone", "Phone", { type: "tel", autoComplete: "tel" })}
        </Section>
        <Section title="Delivery">
          <div className="grid gap-3 sm:grid-cols-3">
            {shippingMethods.map((method) => (
              <Choice key={method.id} name="shippingMethod" value={method.id} checked={method.id === shippingId} onChange={() => setShippingId(method.id)}>
                <span className="font-medium">{method.label}</span>
                <span className="text-xs text-muted-foreground">{method.description}</span>
                <span className="text-sm tabular-nums">{method.price.minor === 0 ? "Free" : formatMoney(method.price, currency)}</span>
              </Choice>
            ))}
          </div>
          {field("name", "Full name", { autoComplete: "name", defaultValue: name, required: true })}
          {!shipping?.pickup && (
            <div className="grid gap-4 sm:grid-cols-2">
              {field("line1", "Address", { autoComplete: "address-line1", className: "sm:col-span-2" })}
              {field("line2", "Apartment, suite", { autoComplete: "address-line2" })}
              {field("city", "City", { autoComplete: "address-level2" })}
              {field("postalCode", "Postal code", { autoComplete: "postal-code" })}
              {field("country", "Country", { autoComplete: "country-name" })}
            </div>
          )}
        </Section>
        <Section title="Payment">
          <div className="grid gap-3 sm:grid-cols-2">
            {paymentMethods.map((method, index) => (
              <Choice key={method.id} name="paymentMethod" value={method.id} defaultChecked={index === 0}>
                <span className="font-medium">{method.label}</span>
                <span className="text-xs text-muted-foreground">{method.online ? "You will be sent to the payment page" : "Pay when you receive the order"}</span>
              </Choice>
            ))}
          </div>
        </Section>
      </div>
      <aside className="h-fit space-y-4 rounded-2xl border bg-muted/30 p-6 lg:sticky lg:top-24">
        <h2 className="font-semibold">Order summary</h2>
        <ul className="space-y-2 text-sm">
          {cart.lines.map((line) => (
            <li key={line.variantId} className="flex justify-between gap-4">
              <span className="text-muted-foreground">
                {line.quantity} × {line.title} {line.variantTitle && `(${line.variantTitle})`}
              </span>
              <span className="tabular-nums">{formatMoney(line.total, currency)}</span>
            </li>
          ))}
        </ul>
        <dl className="space-y-1 border-t pt-4 text-sm">
          <Row label="Subtotal" value={formatMoney(cart.subtotal, currency)} />
          <Row label="Delivery" value={shippingCost === 0 ? "Free" : formatMoney(shippingCost, currency)} />
          <Row label="Total" value={formatMoney(cart.subtotal.minor + shippingCost, currency)} strong />
        </dl>
        {error && !error.fieldErrors && <p className="text-sm text-destructive">{error.message}</p>}
        <Button type="submit" size="lg" className="w-full" disabled={pending || cart.short}>
          {pending ? "Placing order…" : "Place order"}
        </Button>
      </aside>
    </form>
  );
}

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section className="space-y-4">
      <h2 className="text-lg font-semibold">{title}</h2>
      {children}
    </section>
  );
}

function Choice({ children, className, ...props }: React.ComponentProps<"input">) {
  return (
    <label className={cn("relative flex cursor-pointer flex-col gap-1 rounded-xl border p-4 transition-colors has-[:checked]:border-foreground has-[:checked]:bg-muted/50", className)}>
      <input type="radio" className="sr-only" {...props} />
      {children}
    </label>
  );
}

function Row({ label, value, strong }: { label: string; value: string; strong?: boolean }) {
  return (
    <div className={cn("flex justify-between", strong && "pt-2 text-base font-semibold")}>
      <dt className={strong ? "" : "text-muted-foreground"}>{label}</dt>
      <dd className="tabular-nums">{value}</dd>
    </div>
  );
}
