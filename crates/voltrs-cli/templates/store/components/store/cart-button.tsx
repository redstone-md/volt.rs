import { ShoppingBag } from "lucide-react";
import { useEffect, useState } from "react";
import Link from "volt-rs/link";
import { usePathname } from "volt-rs/navigation";

const EVENT = "store:cart-changed";

/** Tells every cart button on the page to reload its count. */
export function notifyCartChanged() {
  window.dispatchEvent(new Event(EVENT));
}

/** Header link to the cart with an item count. The count is fetched in the browser, so pages stay cacheable. */
export function CartButton() {
  const [count, setCount] = useState(0);
  const pathname = usePathname();
  useEffect(() => {
    const load = () =>
      fetch("/api/cart/count")
        .then((r) => (r.ok ? r.json() : { count: 0 }))
        .then((d: { count: number }) => setCount(d.count))
        .catch(() => setCount(0));
    load();
    window.addEventListener(EVENT, load);
    return () => window.removeEventListener(EVENT, load);
  }, [pathname]);
  return (
    <Link href="/cart" className="relative inline-flex size-9 items-center justify-center rounded-full hover:bg-muted" aria-label={`Cart, ${count} items`}>
      <ShoppingBag className="size-5" />
      {count > 0 && (
        <span className="absolute -top-0.5 -right-0.5 flex min-w-5 items-center justify-center rounded-full bg-primary px-1 text-[11px] font-semibold text-primary-foreground tabular-nums">
          {count}
        </span>
      )}
    </Link>
  );
}
