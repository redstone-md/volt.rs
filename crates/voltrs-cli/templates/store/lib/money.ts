import type { Money } from "@volt/api";

const formatters = new Map<string, Intl.NumberFormat>();

/** Formats minor units in the store currency; formatters are cached per currency. */
export function formatMoney(money: Money | number, currency: string) {
  let formatter = formatters.get(currency);
  if (!formatter) {
    formatter = new Intl.NumberFormat("en-US", { style: "currency", currency });
    formatters.set(currency, formatter);
  }
  const minor = typeof money === "number" ? money : money.minor;
  return formatter.format(minor / 100);
}

/** Major units typed in a form ("12.5") to minor units (1250). */
export const toMinor = (value: string) => Math.round(Number.parseFloat(value.replace(",", ".")) * 100);

/** Minor units to the string a price input shows. */
export const toMajor = (minor: number) => (minor / 100).toFixed(2);

/** The symbol of a currency ("$" for USD), for labels next to a bare number. */
export function currencySymbol(currency: string) {
  const parts = new Intl.NumberFormat("en-US", { style: "currency", currency }).formatToParts(0);
  return parts.find((part) => part.type === "currency")?.value ?? currency;
}
