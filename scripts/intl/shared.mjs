// Locales, formats and option keys shared by the Intl data generator and its check.
export const LOCALES = [
  "en-US",
  "en-GB",
  "de-DE",
  "de-AT",
  "de-CH",
  "fr-FR",
  "fr-BE",
  "fr-CH",
  "fr-CA",
  "it-IT",
  "it-CH",
  "es-ES",
  "es-MX",
  "pt-BR",
  "pt-PT",
  "nl-NL",
  "nl-BE",
  "pl-PL",
  "cs-CZ",
  "sk-SK",
  "sl-SI",
  "hr-HR",
  "hu-HU",
  "ro-RO",
  "bg-BG",
  "el-GR",
  "da-DK",
  "sv-SE",
  "fi-FI",
  "nb-NO",
  "et-EE",
  "lv-LV",
  "lt-LT",
  "ga-IE",
  "mt-MT",
  "ca-ES",
  "ru-RU",
  "uk-UA",
  "tr-TR",
  "ja-JP",
  "zh-CN",
  "zh-TW",
  "ko-KR",
  "hi-IN",
];

export const CURRENCIES = [
  "EUR",
  "USD",
  "GBP",
  "CZK",
  "PLN",
  "HUF",
  "CHF",
  "SEK",
  "NOK",
  "DKK",
  "RON",
  "BGN",
  "UAH",
  "RUB",
  "TRY",
  "JPY",
  "CNY",
  "KRW",
  "INR",
  "CAD",
  "AUD",
  "BRL",
  "MXN",
  "ISK",
  "RSD",
];

export const UTC = "UTC";
/** Two instants whose every field differs, to tell "2" from "02" and one name list from another. */
export const DATES = [Date.UTC(2001, 1, 3, 16, 5, 6), Date.UTC(2007, 10, 25, 9, 8, 7)];

export const DATE_FIELDS = {
  weekday: [undefined, "short", "long", "narrow"],
  year: [undefined, "numeric", "2-digit"],
  month: [undefined, "numeric", "2-digit", "short", "long", "narrow"],
  day: [undefined, "numeric", "2-digit"],
};
export const TIME_FIELDS = {
  hour: [undefined, "numeric", "2-digit"],
  minute: [undefined, "numeric", "2-digit"],
  second: [undefined, "numeric", "2-digit"],
};
/** Names of the date patterns, in the order each locale lists them. */
export const PATTERN_KEYS = [
  ...combinations(DATE_FIELDS).map(key),
  ...combinations(TIME_FIELDS).flatMap((o) => [key(o) + "h12", key(o) + "h23"]),
  ...["full", "long", "medium", "short"].flatMap((s) => ["D" + s, "T" + s, "T" + s + "h12", "T" + s + "h23"]),
];
export const UNITS = ["year", "quarter", "month", "week", "day", "hour", "minute", "second"];
export const STYLES = ["long", "short", "narrow"];

/** Every combination of the given option values, without the empty one. */
export function combinations(fields) {
  let out = [{}];
  for (const [field, values] of Object.entries(fields)) {
    out = out.flatMap((base) => values.map((value) => (value ? { ...base, [field]: value } : base)));
  }
  return out.filter((o) => Object.keys(o).length > 0);
}

/** Short key of a set of date/time options, shared with the runtime. */
export function key(options) {
  const short = { numeric: "n", "2-digit": "2", short: "s", long: "l", narrow: "x" };
  return ["weekday", "year", "month", "day", "hour", "minute", "second"]
    .filter((f) => options[f])
    .map((f) => f[0] + (f === "minute" ? "i" : "") + short[options[f]])
    .join("");
}

export const escape = (text) => text.replace(/[{}\\]/g, (c) => "\\" + c);
