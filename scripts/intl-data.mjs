// Generates crates/voltrs/src/ssr/intl-data.json, the locale data behind the server's Intl, from the ICU
// that ships with Node, so server-rendered numbers and dates match what browsers print when they hydrate.
// Run with `node scripts/intl-data.mjs` and commit the result; `node scripts/intl-check.mjs` compares the
// server implementation with Node's Intl.
import { writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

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

const UTC = "UTC";
/** Two instants whose every field differs, to tell "2" from "02" and one name list from another. */
const DATES = [Date.UTC(2001, 1, 3, 16, 5, 6), Date.UTC(2007, 10, 25, 9, 8, 7)];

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
const UNITS = ["year", "quarter", "month", "week", "day", "hour", "minute", "second"];
const STYLES = ["long", "short", "narrow"];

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

function names(locale, field, width, withDay) {
  const out = [];
  for (let i = 0; i < (field === "month" ? 12 : 7); i++) {
    const date = field === "month" ? Date.UTC(2001, i, 15) : Date.UTC(2001, 0, 7 + i);
    const options = { timeZone: UTC, [field]: width, ...(withDay ? { day: "numeric" } : {}) };
    const part = new Intl.DateTimeFormat(locale, options).formatToParts(date).find((p) => p.type === field);
    out.push(part.value.replace(/\u202f/g, " "));
  }
  return out;
}

const escape = (text) => text.replace(/[{}\\]/g, (c) => "\\" + c);

/** Turns formatted parts into a pattern like "{d:n}. {M:lf} {y:n}", checked against both reference dates. */
function pattern(locale, options, lists, zones, periods, flexible) {
  const format = new Intl.DateTimeFormat(locale, { timeZone: UTC, ...options });
  const [first, second] = DATES.map((d) => format.formatToParts(d));
  // Two-digit fields show as such in either date (16:05 hides a padded hour, 09:08 shows it).
  const padded = (index) => [first[index], second[index]].some((p) => p && /^0\d$/.test(p.value));
  const tokens = first.map((part, index) => {
    const other = second[index];
    switch (part.type) {
      case "literal":
        // V8 prints the narrow no-break space ICU puts before AM/PM as a plain space in format().
        return escape(part.value.replace(/\u202f/g, " "));
      case "year":
        return part.value.length === 2 ? "{y:2}" : "{y:n}";
      case "day":
      case "minute":
      case "second":
        return `{${part.type[0]}${part.type === "minute" ? "i" : ""}:${padded(index) ? "2" : "n"}}`;
      case "hour":
        return `{h:${padded(index) ? "2" : "n"}}`;
      case "dayPeriod": {
        // Some locales name the time of day more finely (zh-TW 凌晨, 中午) in some patterns: keep those
        // names hour by hour.
        const byHour = [];
        for (let hour = 0; hour < 24; hour++) {
          const value = format.formatToParts(Date.UTC(2001, 0, 1, hour, 30)).find((p) => p.type === "dayPeriod");
          byHour.push(value?.value.replace(/\u202f/g, " ") ?? "");
        }
        if (byHour.every((value, hour) => value === periods[hour < 12 ? 0 : 1])) return "{a}";
        flexible.hours = byHour;
        return "{b}";
      }
      case "month":
      case "weekday": {
        const field = part.type;
        if (field === "month" && /^\d+$/.test(part.value)) return padded(index) ? "{M:2}" : "{M:n}";
        const letter = field === "month" ? "M" : "E";
        // The names this exact option set prints, for every month or weekday: they can differ from
        // both the format and the standalone lists (abbreviations, cases).
        const own = [];
        for (let i = 0; i < (field === "month" ? 12 : 7); i++) {
          const date = field === "month" ? Date.UTC(2001, i, 15) : Date.UTC(2001, 0, 7 + i);
          own.push(
            format
              .formatToParts(date)
              .find((p) => p.type === field)
              .value.replace(/\u202f/g, " "),
          );
        }
        const same = Object.entries(lists[field]).find(([, list]) => list.join("\u0000") === own.join("\u0000"));
        if (same) return `{${letter}:${same[0]}}`;
        const name = "o" + Object.keys(lists[field]).length;
        lists[field][name] = own;
        return `{${letter}:${name}}`;
      }
      case "timeZoneName":
        return part.value === zones[1] ? "{z:l}" : "{z:s}";
      default:
        throw new Error(`${locale}: unexpected part ${part.type}`);
    }
  });
  return tokens.join("");
}

function dateData(locale) {
  const lists = { month: {}, weekday: {} };
  for (const width of ["long", "short", "narrow"]) {
    lists.month[width[0] + "f"] = names(locale, "month", width, true);
    lists.month[width[0] + "s"] = names(locale, "month", width, false);
    lists.weekday[width[0] + "f"] = names(locale, "weekday", width, true);
    lists.weekday[width[0] + "s"] = names(locale, "weekday", width, false);
  }
  // Drop standalone lists equal to the format ones; the runtime falls back to the format list.
  for (const field of ["month", "weekday"]) {
    for (const width of ["l", "s", "n"]) {
      if (lists[field][width + "s"].join() === lists[field][width + "f"].join()) delete lists[field][width + "s"];
    }
  }
  const period = (hour) =>
    new Intl.DateTimeFormat(locale, { timeZone: UTC, hour: "numeric", hour12: true })
      .formatToParts(Date.UTC(2001, 0, 1, hour))
      .find((p) => p.type === "dayPeriod")
      ?.value.replace(/\u202f/g, " ") ?? "";
  const periods = [period(4), period(16)];
  const flexible = {};
  const cycle = (hour12) =>
    new Intl.DateTimeFormat(locale, { timeZone: UTC, hour: "numeric", hour12 }).resolvedOptions().hourCycle;
  const zone = (style) =>
    new Intl.DateTimeFormat(locale, { timeZone: UTC, timeZoneName: style })
      .formatToParts(0)
      .find((p) => p.type === "timeZoneName").value;
  const zones = [zone("short"), zone("long")];
  const patterns = {};
  const add = (options, name = key(options)) => {
    patterns[name] = pattern(locale, options, lists, zones, periods, flexible);
  };
  for (const options of combinations(DATE_FIELDS)) add(options);
  for (const options of combinations(TIME_FIELDS)) {
    add({ ...options, hour12: true }, key(options) + "h12");
    add({ ...options, hour12: false }, key(options) + "h23");
  }
  const styles = ["full", "long", "medium", "short"];
  for (const style of styles) {
    add({ dateStyle: style }, "D" + style);
    add({ timeStyle: style }, "T" + style);
    add({ timeStyle: style, hour12: true }, "T" + style + "h12");
    add({ timeStyle: style, hour12: false }, "T" + style + "h23");
  }
  // How a date and a time are joined, by the width of the date (dateStyle) or of its month (components).
  const glue = {};
  const join = (name, date, combined) => {
    const datePart = new Intl.DateTimeFormat(locale, { timeZone: UTC, ...date }).format(DATES[0]);
    const timePart = new Intl.DateTimeFormat(locale, { timeZone: UTC, hour: "numeric", minute: "2-digit" }).format(
      DATES[0],
    );
    const whole = new Intl.DateTimeFormat(locale, { timeZone: UTC, ...combined }).format(DATES[0]);
    if (!whole.includes(datePart) || !whole.includes(timePart)) throw new Error(`${locale}: cannot split ${whole}`);
    const at = whole.indexOf(datePart);
    const glued = escape(whole.slice(0, at)) + "{1}" + escape(whole.slice(at + datePart.length));
    glue[name] = glued.replace(escape(timePart), "{0}").replace(/\u202f/g, " ");
  };
  for (const style of styles) {
    join(style, { dateStyle: style }, { dateStyle: style, timeStyle: "short" });
  }
  const time = { hour: "numeric", minute: "2-digit" };
  join(
    "n",
    { year: "numeric", month: "numeric", day: "numeric" },
    { year: "numeric", month: "numeric", day: "numeric", ...time },
  );
  join(
    "s",
    { year: "numeric", month: "short", day: "numeric" },
    { year: "numeric", month: "short", day: "numeric", ...time },
  );
  join(
    "l",
    { year: "numeric", month: "long", day: "numeric" },
    { year: "numeric", month: "long", day: "numeric", ...time },
  );
  join(
    "w",
    { weekday: "long", year: "numeric", month: "long", day: "numeric" },
    {
      weekday: "long",
      year: "numeric",
      month: "long",
      day: "numeric",
      ...time,
    },
  );
  return {
    M: lists.month,
    E: lists.weekday,
    a: periods,
    ...(flexible.hours ? { b: flexible.hours } : {}),
    hc: [cycle(true), cycle(false), new Intl.DateTimeFormat(locale, { hour: "numeric" }).resolvedOptions().hourCycle],
    utc: zones,
    p: PATTERN_KEYS.map((name) => {
      if (!(name in patterns)) throw new Error(`${locale}: no pattern ${name}`);
      return patterns[name];
    }),
    j: glue,
  };
}

function numberData(locale) {
  const parts = (value, options) => new Intl.NumberFormat(locale, options).formatToParts(value);
  const of = (list, type) => list.find((p) => p.type === type)?.value;
  const big = parts(-1234567.891);
  // The smallest number of integer digits before grouping starts, and the group sizes.
  const grouped = (n) => of(parts(n), "group") !== undefined;
  const minimum = grouped(1000) ? 1 : grouped(10000) ? 2 : 3;
  const integers = big.filter((p) => p.type === "integer").map((p) => p.value);
  const primary = integers.at(-1).length;
  const secondary = integers.length > 2 ? integers.at(-2).length : primary;
  /** Template of a formatted number: the number becomes {n}, the currency {s}, signs {-} and {+}. */
  const template = (list) => {
    let out = "";
    let number = false;
    for (const part of list) {
      if (["integer", "group", "decimal", "fraction", "nan", "infinity"].includes(part.type)) {
        if (!number) out += "{n}";
        number = true;
        continue;
      }
      number = false;
      if (part.type === "currency") out += "{s}";
      else if (part.type === "minusSign") out += "{-}";
      else if (part.type === "plusSign") out += "{+}";
      else if (part.type === "percentSign") out += "{%}";
      else out += escape(part.value);
    }
    return out;
  };
  // Templates come without CLDR currency spacing, which the runtime applies only next to digits: NaN
  // shows where ICU puts the symbol on its own.
  const money = (value, display = "symbol", sign = "standard") => {
    const options = { style: "currency", currency: "USD", currencyDisplay: display, currencySign: sign };
    const bare = template(parts(NaN, options));
    let out = template(parts(value, options));
    if (bare.includes("{s}{n}")) out = out.replace("{s}\u00a0{n}", "{s}{n}");
    if (bare.includes("{n}{s}")) out = out.replace("{n}\u00a0{s}", "{n}{s}");
    return out;
  };
  const cash = parts(1234567.5, { style: "currency", currency: "USD" });
  const symbols = {};
  const narrow = {};
  for (const currency of CURRENCIES) {
    const symbol = of(parts(1, { style: "currency", currency }), "currency");
    const slim = of(parts(1, { style: "currency", currency, currencyDisplay: "narrowSymbol" }), "currency");
    if (symbol !== currency) symbols[currency] = symbol;
    if (slim !== symbol) narrow[currency] = slim;
  }
  return {
    d: of(big, "decimal"),
    g: of(big, "group"),
    m: of(big, "minusSign"),
    pl: of(parts(1, { signDisplay: "always" }), "plusSign"),
    nan: of(parts(NaN), "nan"),
    inf: of(parts(Infinity), "infinity"),
    gr: [minimum, primary, secondary],
    pc: [template(parts(0.5, { style: "percent" })), template(parts(-0.5, { style: "percent" }))],
    pcs: of(parts(0.5, { style: "percent" }), "percentSign"),
    c: [money(1), money(-1)],
    cc: [money(1, "code"), money(-1, "code")],
    cs: symbols,
    cn: narrow,
    ac: [money(1, "symbol", "accounting"), money(-1, "symbol", "accounting")],
    cg: of(cash, "group"),
    cd: of(cash, "decimal"),
  };
}

/** Plural categories with a sample integer for each, as Node's PluralRules sorts them. */
function samples(locale) {
  const rules = new Intl.PluralRules(locale);
  const out = {};
  for (let n = 0; n < 1000; n++) {
    const category = rules.select(n);
    out[category] ??= n;
  }
  for (const n of [1.5, 0.5, 2.5]) out[rules.select(n)] ??= n;
  return out;
}

function pluralData(locale) {
  return ["cardinal", "ordinal"].map(
    (type) => new Intl.PluralRules(locale, { type }).resolvedOptions().pluralCategories,
  );
}

function relativeData(locale) {
  const out = {};
  const categories = samples(locale);
  for (const style of STYLES) {
    const always = new Intl.RelativeTimeFormat(locale, { style, numeric: "always" });
    const auto = new Intl.RelativeTimeFormat(locale, { style, numeric: "auto" });
    for (const unit of UNITS) {
      const entry = { p: {}, f: {}, a: {} };
      for (const [category, sample] of Object.entries(categories)) {
        for (const [sign, side] of [
          [-1, "p"],
          [1, "f"],
        ]) {
          const parts = always.formatToParts(sign * sample, unit);
          entry[side][category] = parts
            .map((p) => (p.type === "literal" ? escape(p.value) : "{0}"))
            .join("")
            .replace(/(\{0\})+/g, "{0}");
        }
      }
      for (const value of [-2, -1, 0, 1, 2]) {
        const text = auto.format(value, unit);
        if (text !== always.format(value, unit)) entry.a[value] = text;
      }
      out[`${unit}:${style[0]}`] = entry;
    }
  }
  return out;
}

function listData(locale) {
  const out = {};
  for (const type of ["conjunction", "disjunction", "unit"]) {
    for (const style of STYLES) {
      const format = new Intl.ListFormat(locale, { type, style });
      const between = (items, from, to) => {
        const text = format.format(items);
        return text.slice(text.indexOf(from) + from.length, text.indexOf(to));
      };
      out[`${type[0]}:${style[0]}`] = [
        between(["\u0001", "\u0002"], "\u0001", "\u0002"),
        between(["\u0001", "\u0002", "\u0003"], "\u0001", "\u0002"),
        between(["\u0001", "\u0002", "\u0003", "\u0004"], "\u0002", "\u0003"),
        between(["\u0001", "\u0002", "\u0003"], "\u0002", "\u0003"),
      ];
    }
  }
  return out;
}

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
