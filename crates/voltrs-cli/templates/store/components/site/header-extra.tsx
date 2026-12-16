import { Search } from "lucide-react";
import Form from "volt-rs/form";

import { CartButton } from "@/components/store/cart-button";

/** Search and the cart in the site header. */
export function HeaderExtra() {
  return (
    <div className="flex items-center gap-2">
      <Form action="/search" className="relative hidden md:block">
        <Search className="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
        <input
          name="q"
          type="search"
          placeholder="Search products"
          aria-label="Search products"
          className="h-9 w-48 rounded-full border bg-transparent pr-3 pl-8 text-sm outline-none focus-visible:ring-2 focus-visible:ring-ring/50 lg:w-64"
        />
      </Form>
      <CartButton />
    </div>
  );
}
