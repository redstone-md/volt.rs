// Compares the server runtime's Intl (crates/voltrs/src/ssr/intl/) with Node's ICU on many inputs and
// prints every difference: `node scripts/intl-check.mjs [locale...]`. Exits 1 when any output differs.
import { readFileSync, readdirSync } from "node:fs";
import vm from "node:vm";
import { CURRENCIES, DATE_FIELDS, LOCALES, TIME_FIELDS, combinations } from "./intl-data.mjs";

const root = new URL("../crates/voltrs/src/ssr/", import.meta.url);
const data = JSON.parse(readFileSync(new URL("intl-data.json", root), "utf8"));
const context = vm.createContext({
  console,
  __volt_host: {
    intlMeta: () => JSON.stringify({ keys: data.keys, digits: data.digits, locales: Object.keys(data.locales) }),
    intl: (tag) => JSON.stringify(data.locales[tag]),
    timeZone: () => "UTC",
  },
});
vm.runInContext("delete globalThis.Intl;", context);
// The fragments share one function scope, joined in file order as ssr/mod.rs does.
const parts = readdirSync(new URL("intl/", root)).filter((name) => name.endsWith(".js")).sort();
const intl = parts.map((name) => readFileSync(new URL(`intl/${name}`, root), "utf8")).join("\n");
vm.runInContext(`(() => {\n${intl}\n})();`, context);
const server = context.Intl;

const locales = process.argv.slice(2).length ? process.argv.slice(2) : LOCALES;
let failures = 0;
let checks = 0;
const seen = new Map();
function compare(label, expected, actual) {
  checks++;
  if (expected === actual) return;
  failures++;
  const group = label.split(" ").slice(1, 3).join(" ");
  const count = (seen.get(group) ?? 0) + 1;
  seen.set(group, count);
  if (count <= 2 && process.env.VERBOSE)
    console.log(`${label}\n  icu:    ${JSON.stringify(expected)}\n  server: ${JSON.stringify(actual)}`);
}
function run(label, native, mine) {
  let expected;
  let actual;
  try {
    expected = native();
  } catch (error) {
    expected = `throws ${error.constructor.name}`;
  }
  try {
    actual = mine();
  } catch (error) {
    actual = `throws ${error.constructor.name}: ${error.message}`;
  }
  compare(label, expected, actual);
}

const numbers = [
  0,
  -0,
  1,
  -1,
  2,
  5,
  12,
  0.5,
  1.005,
  2.675,
  1234,
  12345,
  -1234.5678,
  1234567.891,
  0.000123,
  1e21,
  123456789012,
  NaN,
  Infinity,
  -Infinity,
  999.9995,
];
const numberOptions = [
  {},
  { maximumFractionDigits: 2 },
  { minimumFractionDigits: 2, maximumFractionDigits: 2 },
  { maximumFractionDigits: 0 },
  { minimumIntegerDigits: 3 },
  { useGrouping: false },
  { useGrouping: "always" },
  { signDisplay: "always" },
  { signDisplay: "exceptZero" },
  { signDisplay: "never" },
  { maximumSignificantDigits: 3 },
  { minimumSignificantDigits: 5 },
  { style: "percent" },
  { style: "percent", maximumFractionDigits: 1 },
  { trailingZeroDisplay: "stripIfInteger", minimumFractionDigits: 2 },
  ...CURRENCIES.map((currency) => ({ style: "currency", currency })),
  ...["EUR", "USD", "CZK", "JPY", "CHF"].flatMap((currency) => [
    { style: "currency", currency, currencyDisplay: "code" },
    { style: "currency", currency, currencyDisplay: "narrowSymbol" },
    { style: "currency", currency, currencySign: "accounting" },
    { style: "currency", currency, maximumFractionDigits: 0 },
  ]),
];
const dates = [
  Date.UTC(2026, 0, 1, 0, 0, 0),
  Date.UTC(2026, 11, 8, 12, 30, 5),
  Date.UTC(1999, 6, 4, 23, 59, 59),
  Date.UTC(2024, 1, 29, 7, 3, 9),
];
const dateOptions = [
  {},
  ...combinations(DATE_FIELDS),
  ...combinations(TIME_FIELDS),
  ...combinations(TIME_FIELDS).map((o) => ({ ...o, hour12: true })),
  ...combinations(TIME_FIELDS).map((o) => ({ ...o, hour12: false })),
  { year: "numeric", month: "long", day: "numeric", hour: "numeric", minute: "2-digit" },
  { year: "numeric", month: "short", day: "numeric", hour: "2-digit", minute: "2-digit" },
  { year: "numeric", month: "numeric", day: "numeric", hour: "numeric", minute: "numeric", second: "numeric" },
  { weekday: "long", year: "numeric", month: "long", day: "numeric", hour: "numeric", minute: "2-digit" },
  { month: "short", day: "numeric", hour: "numeric", minute: "2-digit" },
  ...["full", "long", "medium", "short"].flatMap((style) => [
    { dateStyle: style },
    { timeStyle: style },
    { dateStyle: style, timeStyle: "short" },
    { dateStyle: style, timeStyle: style },
    { timeStyle: style, hour12: true },
    { timeStyle: style, hour12: false },
  ]),
];

for (const locale of locales) {
  for (const options of numberOptions) {
    const nf = new Intl.NumberFormat(locale, options);
    const mine = new server.NumberFormat(locale, options);
    for (const value of numbers) {
      run(
        `${locale} number ${JSON.stringify(options)} ${value}`,
        () => nf.format(value),
        () => mine.format(value),
      );
    }
  }
  run(
    `${locale} number toLocaleString`,
    () => (1234.5).toLocaleString(locale),
    () => vm.runInContext(`(1234.5).toLocaleString(${JSON.stringify(locale)})`, context),
  );
  for (const options of dateOptions) {
    const full = { ...options, timeZone: "UTC" };
    for (const date of dates) {
      run(
        `${locale} date ${JSON.stringify(options)} ${new Date(date).toISOString()}`,
        () => new Intl.DateTimeFormat(locale, full).format(date),
        () => new server.DateTimeFormat(locale, full).format(date),
      );
    }
  }
  for (const method of ["toLocaleString", "toLocaleDateString", "toLocaleTimeString"]) {
    run(
      `${locale} date ${method}`,
      () => new Date(dates[1])[method](locale, { timeZone: "UTC" }),
      () => vm.runInContext(`new Date(${dates[1]}).${method}(${JSON.stringify(locale)}, { timeZone: "UTC" })`, context),
    );
  }
  for (const type of ["cardinal", "ordinal"]) {
    const native = new Intl.PluralRules(locale, { type });
    const mine = new server.PluralRules(locale, { type });
    for (const n of [...Array(230).keys(), 1000, 1000000, 2000000, 0.5, 1.5, 2.5, 0.1, 1.1, 2.1, 11.1, 0.25, 21.5]) {
      run(
        `${locale} plural:${type} ${n}`,
        () => native.select(n),
        () => mine.select(n),
      );
    }
    run(
      `${locale} plural:${type} categories`,
      () => native.resolvedOptions().pluralCategories.join(),
      () => mine.resolvedOptions().pluralCategories.join(),
    );
  }
  for (const style of ["long", "short", "narrow"]) {
    for (const numeric of ["always", "auto"]) {
      const native = new Intl.RelativeTimeFormat(locale, { style, numeric });
      const mine = new server.RelativeTimeFormat(locale, { style, numeric });
      for (const unit of ["year", "quarter", "month", "week", "day", "hour", "minute", "second"]) {
        for (const value of [-1234, -22, -5, -3, -2, -1, 0, 1, 2, 3, 5, 11, 21, 1.5]) {
          run(
            `${locale} relative ${style}/${numeric} ${value} ${unit}`,
            () => native.format(value, unit),
            () => mine.format(value, unit),
          );
        }
      }
    }
  }
  for (const type of ["conjunction", "disjunction", "unit"]) {
    for (const style of ["long", "short", "narrow"]) {
      for (const items of [[], ["a"], ["a", "b"], ["a", "b", "c"], ["a", "b", "c", "d", "e"]]) {
        run(
          `${locale} list ${type}/${style} ${items.length}`,
          () => new Intl.ListFormat(locale, { type, style }).format(items),
          () => new server.ListFormat(locale, { type, style }).format(items),
        );
      }
    }
  }
}
for (const [group, count] of [...seen].sort((a, b) => b[1] - a[1]).slice(0, 40)) console.log(count, group);
console.log(`${checks} checks, ${failures} differences (ICU ${process.versions.icu})`);
process.exit(failures ? 1 : 0);
