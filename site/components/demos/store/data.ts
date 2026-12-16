// A small catalog in the shape of the store template's seed data.

export type Warehouse = { id: string; name: string; priority: number };
export const WAREHOUSES: Warehouse[] = [
  { id: "main", name: "Main warehouse", priority: 1 },
  { id: "east", name: "East hub", priority: 2 },
];

export type Category = { slug: string; name: string; parent?: string };
export const CATEGORIES: Category[] = [
  { slug: "apparel", name: "Apparel" },
  { slug: "t-shirts", name: "T-shirts", parent: "apparel" },
  { slug: "hoodies", name: "Hoodies", parent: "apparel" },
  { slug: "footwear", name: "Footwear" },
  { slug: "sneakers", name: "Sneakers", parent: "footwear" },
  { slug: "home", name: "Home" },
  { slug: "mugs", name: "Mugs", parent: "home" },
];

export type Product = { slug: string; title: string; brand: string; category: string; cents: number; was?: number; hue: [string, string]; variants: string[]; sku: string };
export const PRODUCTS: Product[] = [
  { slug: "arc-mug", title: "Arc Mug", brand: "Field & Co", category: "mugs", cents: 1800, hue: ["#a7f3d0", "#22c55e"], variants: ["One size"], sku: "MG-ARC" },
  { slug: "speckle-mug", title: "Speckle Mug", brand: "Field & Co", category: "mugs", cents: 2200, hue: ["#fed7aa", "#f97316"], variants: ["One size"], sku: "MG-SPK" },
  { slug: "travel-tumbler", title: "Travel Tumbler", brand: "Northbound", category: "mugs", cents: 2900, hue: ["#d9f99d", "#84cc16"], variants: ["350 ml", "500 ml"], sku: "MG-TRV" },
  { slug: "drift-low", title: "Drift Low", brand: "Stride Lab", category: "sneakers", cents: 11500, was: 13900, hue: ["#fbcfe8", "#db2777"], variants: ["40", "41", "42", "43", "44"], sku: "SN-DRIFT" },
  { slug: "pulse-runner", title: "Pulse Runner", brand: "Stride Lab", category: "sneakers", cents: 12900, hue: ["#bfdbfe", "#2563eb"], variants: ["41", "42", "43"], sku: "SN-PULSE" },
  { slug: "core-tee", title: "Core Tee", brand: "Volt Supply", category: "t-shirts", cents: 2600, hue: ["#e9d5ff", "#9333ea"], variants: ["S", "M", "L", "XL"], sku: "TS-CORE" },
  { slug: "signal-tee", title: "Signal Tee", brand: "Northbound", category: "t-shirts", cents: 2800, hue: ["#fef08a", "#eab308"], variants: ["S", "M", "L"], sku: "TS-SGNL" },
  { slug: "loop-hoodie", title: "Loop Hoodie", brand: "Volt Supply", category: "hoodies", cents: 6400, hue: ["#c7d2fe", "#4f46e5"], variants: ["M", "L", "XL"], sku: "HD-LOOP" },
];

/** Stock per product and warehouse; Arc Mug is split so checkout has to take from both. */
export type Stock = Record<string, Record<string, number>>;
export const seedStock = (): Stock =>
  Object.fromEntries(PRODUCTS.map((p, i) => [p.slug, p.slug === "arc-mug" ? { main: 1, east: 2 } : { main: 4 + (i % 3) * 3, east: 2 + (i % 2) * 5 }]));

export const inCategory = (p: Product, slug: string) => p.category === slug || CATEGORIES.find((c) => c.slug === p.category)?.parent === slug;
export const total = (s: Stock, slug: string) => Object.values(s[slug] ?? {}).reduce((a, b) => a + b, 0);

/** Takes `qty` units from warehouses in priority order, like inventory/domain/allocation.rs. */
export function allocate(stock: Stock, slug: string, qty: number): { from: string; qty: number }[] | null {
  if (total(stock, slug) < qty) return null;
  const out: { from: string; qty: number }[] = [];
  let left = qty;
  for (const w of [...WAREHOUSES].sort((a, b) => a.priority - b.priority)) {
    const take = Math.min(left, stock[slug][w.id] ?? 0);
    if (take) out.push({ from: w.id, qty: take });
    left -= take;
  }
  return out;
}

export type Line = { slug: string; variant: string; qty: number };
export type Order = { number: string; email: string; lines: (Line & { cents: number; from: { from: string; qty: number }[] })[]; shipping: "pickup" | "courier"; payment: "stripe" | "yookassa" | "cod"; status: "awaiting payment" | "paid" | "confirmed" };
