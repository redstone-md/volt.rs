import type { Interval, PlanView } from "@volt/api";

/** Whole dollars per month, as the pricing cards show them; yearly prices are spread over twelve months. */
export function monthlyPrice(plan: PlanView, interval: Interval) {
  const cents = interval === "year" ? plan.yearly / 12 : plan.monthly;
  return `$${Math.round(cents / 100)}`;
}

export function formatDate(seconds: number) {
  return new Date(seconds * 1000).toLocaleDateString("en-US", { dateStyle: "medium", timeZone: "UTC" });
}
