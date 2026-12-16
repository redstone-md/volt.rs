const money = new Intl.NumberFormat("en-US", { style: "currency", currency: "USD" });

/** Formats an amount in cents as dollars. */
export const formatMoney = (cents: number) => money.format(cents / 100);

export const formatPercent = (ratio: number) => `${(ratio * 100).toFixed(1)}%`;
