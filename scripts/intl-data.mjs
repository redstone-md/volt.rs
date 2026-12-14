// Generates crates/voltrs/src/ssr/intl-data.json, the locale data behind the server's Intl, from the ICU
// that ships with Node, so server-rendered numbers and dates match what browsers print when they hydrate.
// Run with `node scripts/intl-data.mjs` and commit the result; `node scripts/intl-check.mjs` compares the
// server implementation with Node's Intl.
import { writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dateData } from "./intl/dates.mjs";
import { listData, numberData, pluralData, relativeData } from "./intl/numbers.mjs";
import { CURRENCIES, LOCALES, PATTERN_KEYS } from "./intl/shared.mjs";

export { CURRENCIES, DATE_FIELDS, LOCALES, PATTERN_KEYS, TIME_FIELDS, combinations, key } from "./intl/shared.mjs";

export function build() {
  const locales = {};
  for (const locale of LOCALES) {
    locales[locale] = {
      n: numberData(locale),
      d: dateData(locale),
      r: relativeData(locale),
      l: listData(locale),
      pc: pluralData(locale),
    };
  }
  const digits = {};
  for (const currency of CURRENCIES) {
    digits[currency] = new Intl.NumberFormat("en", {
      style: "currency",
      currency,
    }).resolvedOptions().maximumFractionDigits;
  }
  return { icu: process.versions.icu, keys: PATTERN_KEYS, digits, locales };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const out = new URL("../crates/voltrs/src/ssr/intl-data.json", import.meta.url);
  const json = JSON.stringify(build());
  writeFileSync(out, json + "\n");
  console.log(`wrote ${fileURLToPath(out)} (${(json.length / 1024).toFixed(0)} KB, ICU ${process.versions.icu})`);
}
