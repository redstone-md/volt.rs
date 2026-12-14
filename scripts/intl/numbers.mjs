// NumberFormat, PluralRules, RelativeTimeFormat and ListFormat data.
import { CURRENCIES, STYLES, UNITS, escape } from "./shared.mjs";

export function numberData(locale) {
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

export function pluralData(locale) {
  return ["cardinal", "ordinal"].map(
    (type) => new Intl.PluralRules(locale, { type }).resolvedOptions().pluralCategories,
  );
}

export function relativeData(locale) {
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

export function listData(locale) {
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
