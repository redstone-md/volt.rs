// The dashboard template's seed data, computed the same way as server/orders/store.rs.

export type Status = "pending" | "paid" | "shipped" | "refunded";
export const STATUSES: Status[] = ["pending", "paid", "shipped", "refunded"];
export type Order = { id: number; customer: string; email: string; amountCents: number; status: Status; day: number };

const CUSTOMERS = ["Ada Lovelace", "Alan Turing", "Grace Hopper", "Linus Torvalds", "Margaret Hamilton", "Ken Thompson", "Barbara Liskov", "Dennis Ritchie"];

export const SEED: Order[] = Array.from({ length: 48 }, (_, i) => {
  const id = i + 1;
  const customer = CUSTOMERS[(id * 5) % CUSTOMERS.length];
  return {
    id,
    customer,
    email: `${customer.split(" ")[0].toLowerCase()}@example.com`,
    amountCents: ((id * 3719) % 45000) + 1500,
    status: STATUSES[Math.floor((id * 7) / 3) % 4],
    day: ((id * 11) % 30) + 1,
  };
});

export function overview(orders: Order[]) {
  const counted = orders.filter((o) => o.status !== "refunded");
  const revenue = counted.reduce((s, o) => s + o.amountCents, 0);
  const days = Array.from({ length: 30 }, (_, d) => counted.filter((o) => o.day === d + 1).reduce((s, o) => s + o.amountCents, 0));
  return {
    revenue,
    count: orders.length,
    pending: orders.filter((o) => o.status === "pending").length,
    refundRate: orders.filter((o) => o.status === "refunded").length / orders.length,
    days,
    recent: [...orders].sort((a, b) => b.id - a.id).slice(0, 5),
  };
}

export const PAGE_SIZE = 10;
