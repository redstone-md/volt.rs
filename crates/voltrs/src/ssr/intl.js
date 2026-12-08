// Intl for the server runtime. QuickJS has no Intl, so React would print numbers and dates differently on
// the server than in the browser and hydration would not match. This implements the common parts of
// NumberFormat, DateTimeFormat, PluralRules, RelativeTimeFormat, ListFormat and Collator from CLDR data
// generated out of ICU (scripts/intl-data.mjs); `__volt_host.intl(tag)` hands out one locale at a time.
(() => {
  const g = globalThis;
  if (g.Intl && typeof g.Intl.NumberFormat === "function" && typeof g.Intl.DateTimeFormat === "function") return;
  const host = g.__volt_host;
  const meta = JSON.parse(host.intlMeta());
  const TAGS = new Set(meta.locales);
  const BY_LANGUAGE = {};
  for (const tag of meta.locales) BY_LANGUAGE[tag.split("-")[0]] ??= tag;
  BY_LANGUAGE.no ??= BY_LANGUAGE.nb;
  const DEFAULT = "en-US";
  const loaded = new Map();
  const load = (tag) => {
    let data = loaded.get(tag);
    if (!data) {
      data = JSON.parse(host.intl(tag));
      data.d.patterns = {};
      meta.keys.forEach((name, i) => (data.d.patterns[name] = data.d.p[i]));
      loaded.set(tag, data);
    }
    return data;
  };

  // ---------------------------------------------------------------------------------------------- locales

  function canonical(tag) {
    const parts = tag.replace(/_/g, "-").split("-u-")[0].split("-");
    if (!/^[a-zA-Z]{2,8}$/.test(parts[0])) throw new RangeError(`Incorrect locale information provided`);
    return parts
      .map((part, i) => {
        if (i === 0) return part.toLowerCase();
        if (part.length === 4 && /^[a-zA-Z]+$/.test(part)) return part[0].toUpperCase() + part.slice(1).toLowerCase();
        if (part.length === 2 || /^\d{3}$/.test(part)) return part.toUpperCase();
        return part.toLowerCase();
      })
      .join("-");
  }

  function requested(locales) {
    if (locales === undefined) return [];
    const list = typeof locales === "string" || locales instanceof Locale ? [locales] : Array.from(locales);
    return [...new Set(list.map((l) => canonical(String(l))))];
  }

  /** The data tag serving a canonical locale, or undefined. */
  function match(locale) {
    if (TAGS.has(locale)) return locale;
    const [language, ...rest] = locale.split("-");
    const script = rest.find((p) => p.length === 4);
    const region = rest.find((p) => p.length === 2);
    if (language === "zh") {
      if (script === "Hant" || ["TW", "HK", "MO"].includes(region)) return "zh-TW";
      return "zh-CN";
    }
    if (region && TAGS.has(`${language}-${region}`)) return `${language}-${region}`;
    return BY_LANGUAGE[language];
  }

  /** `{ locale, tag }`: what resolvedOptions reports and which data formats. */
  function resolve(locales) {
    for (const locale of requested(locales)) {
      const tag = match(locale);
      if (tag) return { locale: TAGS.has(locale) || !locale.includes("-") ? locale : tag, tag };
    }
    return { locale: DEFAULT, tag: DEFAULT };
  }

  const supportedLocalesOf = (locales) => requested(locales).filter((l) => match(l));

  const option = (options, name, allowed, fallback) => {
    const value = options[name];
    if (value === undefined) return fallback;
    const text = String(value);
    if (allowed && !allowed.includes(text)) throw new RangeError(`Value ${text} out of range for ${name}`);
    return text;
  };
  const numberOption = (options, name, min, max, fallback) => {
    const value = options[name];
    if (value === undefined) return fallback;
    const number = Math.floor(Number(value));
    if (!(number >= min && number <= max)) throw new RangeError(`${name} value is out of range.`);
    return number;
  };
  const objectOf = (options) => (options === undefined ? {} : Object(options));

  /** Splits "a{x}b\{c" into literal strings and `{ token }` objects. */
  function tokens(template) {
    const out = [];
    let text = "";
    for (let i = 0; i < template.length; i++) {
      const c = template[i];
      if (c === "\\") {
        text += template[++i];
      } else if (c === "{") {
        const end = template.indexOf("}", i);
        if (text) out.push(text);
        text = "";
        out.push({ token: template.slice(i + 1, end) });
        i = end;
      } else {
        text += c;
      }
    }
    if (text) out.push(text);
    return out;
  }
  const memo = new Map();
  const parsed = (template) => {
    let out = memo.get(template);
    if (!out) memo.set(template, (out = tokens(template)));
    return out;
  };

  // ----------------------------------------------------------------------------------------------- numbers

  /** The exact decimal digits of a value: `{ negative, int, frac }` or `{ special }`. */
  function decimal(value, shift = 0) {
    let text;
    if (typeof value === "bigint") text = value.toString();
    else if (typeof value === "string" && /^\s*[-+]?(\d+\.?\d*|\.\d+)(e[-+]?\d+)?\s*$/i.test(value))
      text = value.trim();
    else {
      const number = Number(value);
      if (Number.isNaN(number)) return { special: "nan", negative: false };
      if (!Number.isFinite(number)) return { special: "inf", negative: number < 0 };
      text = Object.is(number, -0) ? "-0" : String(number);
    }
    let negative = false;
    if (text[0] === "-" || text[0] === "+") {
      negative = text[0] === "-";
      text = text.slice(1);
    }
    let exponent = shift;
    const e = text.search(/e/i);
    if (e >= 0) {
      exponent += Number(text.slice(e + 1));
      text = text.slice(0, e);
    }
    const dot = text.indexOf(".");
    let digits = dot < 0 ? text : text.slice(0, dot) + text.slice(dot + 1);
    let point = (dot < 0 ? text.length : dot) + exponent;
    if (point <= 0) {
      digits = "0".repeat(1 - point) + digits;
      point = 1;
    }
    if (point > digits.length) digits += "0".repeat(point - digits.length);
    const int = digits.slice(0, point).replace(/^0+(?=\d)/, "");
    return { negative, int: int || "0", frac: digits.slice(point) };
  }

  /** Adds one to a string of digits. */
  function increment(digits) {
    const chars = digits.split("");
    let i = chars.length - 1;
    while (i >= 0) {
      if (chars[i] === "9") {
        chars[i] = "0";
        i--;
      } else {
        chars[i] = String(Number(chars[i]) + 1);
        return chars.join("");
      }
    }
    return "1" + chars.join("");
  }

  /** Rounds half away from zero (ICU's halfExpand) to `places` fraction digits (negative: integer places). */
  function roundTo(int, frac, places) {
    const all = int + frac;
    const cut = int.length + places;
    if (cut >= all.length)
      return { int, frac: frac.padEnd(Math.max(places, 0), "0").slice(0, Math.max(places, frac.length)) };
    if (cut < 0) return { int: "0", frac: "" };
    let kept = all.slice(0, cut);
    if (all[cut] >= "5") kept = increment(kept || "0");
    const intLength = kept.length - Math.max(places, 0);
    const whole = kept.slice(0, Math.max(intLength, 0)) || "0";
    return {
      int: (places < 0 ? whole + "0".repeat(-places) : whole).replace(/^0+(?=\d)/, ""),
      frac: places > 0 ? kept.slice(intLength).padStart(places, "0") : "",
    };
  }

  function roundNumber(value, o) {
    let { int, frac } = value;
    if (o.maximumSignificantDigits !== undefined) {
      const digits = (int + frac).replace(/^0+/, "");
      // Position of the first significant digit relative to the point; zero counts its one integer digit.
      const leading = digits ? (int === "0" ? -(frac.length - frac.replace(/^0+/, "").length) : int.length) : 1;
      ({ int, frac } = roundTo(int, frac, o.maximumSignificantDigits - leading));
      frac = frac.replace(/0+$/, "");
      // Pad to the minimum number of significant digits, counted from the first non-zero digit (or the
      // single integer zero of 0).
      const zero = /^0*$/.test(int + frac);
      const first = zero ? 1 : int === "0" ? -(frac.length - frac.replace(/^0+/, "").length) : int.length;
      frac = frac.padEnd(Math.max(o.minimumSignificantDigits - first, 0), "0");
    } else {
      ({ int, frac } = roundTo(int, frac, o.maximumFractionDigits));
      frac = frac.replace(/0+$/, "");
      if (!(o.trailingZeroDisplay === "stripIfInteger" && !frac)) frac = frac.padEnd(o.minimumFractionDigits, "0");
    }
    int = int.padStart(o.minimumIntegerDigits, "0");
    return { int, frac };
  }

  function group(int, n, grouping) {
    const [minimum, primary, secondary] = n.gr;
    const min = grouping === "always" ? 1 : grouping === "min2" ? Math.max(minimum, 2) : minimum;
    if (grouping === false || int.length < primary + min) return [int];
    const out = [int.slice(-primary)];
    let rest = int.slice(0, -primary);
    while (rest.length > secondary) {
      out.unshift(rest.slice(-secondary));
      rest = rest.slice(0, -secondary);
    }
    out.unshift(rest);
    return out;
  }

  const SYMBOL = /[\p{S}\p{Z}]/u;

  class NumberFormat {
    #o;
    #data;
    constructor(locales, options) {
      const o = objectOf(options);
      const { locale, tag } = resolve(locales);
      this.#data = load(tag).n;
      const style = option(o, "style", ["decimal", "percent", "currency", "unit"], "decimal");
      let currency = o.currency === undefined ? undefined : String(o.currency);
      if (currency !== undefined) {
        if (!/^[a-zA-Z]{3}$/.test(currency)) throw new RangeError(`Invalid currency code : ${currency}`);
        currency = currency.toUpperCase();
      }
      if (style === "currency" && currency === undefined)
        throw new TypeError("Currency code is required with currency style.");
      const currencyDisplay = option(o, "currencyDisplay", ["code", "symbol", "narrowSymbol", "name"], "symbol");
      const currencySign = option(o, "currencySign", ["standard", "accounting"], "standard");
      const unit = o.unit === undefined ? undefined : String(o.unit);
      if (style === "unit" && unit === undefined) throw new TypeError("Unit is required with unit style.");
      const notation = option(o, "notation", ["standard", "scientific", "engineering", "compact"], "standard");
      const digits = style === "currency" ? (meta.digits[currency] ?? 2) : 0;
      const minimumIntegerDigits = numberOption(o, "minimumIntegerDigits", 1, 21, 1);
      const minFractionDefault = style === "currency" && notation !== "compact" ? digits : 0;
      const maxFractionDefault =
        style === "currency" && notation !== "compact"
          ? digits
          : style === "percent"
            ? 0
            : notation === "compact"
              ? 0
              : 3;
      let minimumFractionDigits = numberOption(o, "minimumFractionDigits", 0, 100, undefined);
      let maximumFractionDigits = numberOption(o, "maximumFractionDigits", 0, 100, undefined);
      if (minimumFractionDigits === undefined)
        minimumFractionDigits = Math.min(minFractionDefault, maximumFractionDigits ?? 100);
      if (maximumFractionDigits === undefined)
        maximumFractionDigits = Math.max(maxFractionDefault, minimumFractionDigits);
      else if (minimumFractionDigits > maximumFractionDigits)
        throw new RangeError("maximumFractionDigits value is out of range.");
      const resolved = {
        locale,
        numberingSystem: "latn",
        style,
        ...(style === "currency" ? { currency, currencyDisplay, currencySign } : {}),
        ...(style === "unit"
          ? { unit, unitDisplay: option(o, "unitDisplay", ["short", "narrow", "long"], "short") }
          : {}),
        minimumIntegerDigits,
        minimumFractionDigits,
        maximumFractionDigits,
      };
      if (o.minimumSignificantDigits !== undefined || o.maximumSignificantDigits !== undefined) {
        resolved.minimumSignificantDigits = numberOption(o, "minimumSignificantDigits", 1, 21, 1);
        resolved.maximumSignificantDigits = numberOption(
          o,
          "maximumSignificantDigits",
          resolved.minimumSignificantDigits,
          21,
          21,
        );
        delete resolved.minimumFractionDigits;
        delete resolved.maximumFractionDigits;
      }
      const useGrouping = o.useGrouping;
      resolved.useGrouping =
        useGrouping === undefined || useGrouping === "auto" || useGrouping === "true"
          ? notation === "compact"
            ? "min2"
            : "auto"
          : useGrouping === false || useGrouping === "false"
            ? false
            : useGrouping === true
              ? "always"
              : option(o, "useGrouping", ["always", "auto", "min2"], "auto");
      resolved.notation = notation;
      resolved.signDisplay = option(o, "signDisplay", ["auto", "never", "always", "exceptZero", "negative"], "auto");
      resolved.roundingIncrement = 1;
      resolved.roundingMode = "halfExpand";
      resolved.roundingPriority = "auto";
      resolved.trailingZeroDisplay = option(o, "trailingZeroDisplay", ["auto", "stripIfInteger"], "auto");
      this.#o = resolved;
    }

    #parts(value) {
      const o = this.#o;
      const n = this.#data;
      const number = decimal(value, o.style === "percent" ? 2 : 0);
      let digits = [];
      let zero = false;
      if (number.special === "nan") digits = [{ type: "nan", value: n.nan }];
      else if (number.special === "inf") digits = [{ type: "infinity", value: n.inf }];
      else {
        const { int, frac } = roundNumber(number, {
          ...o,
          minimumFractionDigits: o.minimumFractionDigits ?? 0,
          maximumFractionDigits: o.maximumFractionDigits ?? 0,
        });
        zero = /^0*$/.test(int + frac);
        const money = o.style === "currency";
        const groups = group(int, n, o.useGrouping);
        groups.forEach((part, i) => {
          if (i) digits.push({ type: "group", value: money ? n.cg : n.g });
          digits.push({ type: "integer", value: part });
        });
        if (frac) digits.push({ type: "decimal", value: money ? n.cd : n.d }, { type: "fraction", value: frac });
      }
      const negative = number.negative && number.special !== "nan";
      const sign = {
        auto: negative ? "-" : "",
        always: negative ? "-" : "+",
        never: "",
        exceptZero: zero || number.special === "nan" ? "" : negative ? "-" : "+",
        negative: negative && !zero ? "-" : "",
      }[o.signDisplay];
      let template;
      let symbol = "";
      if (o.style === "currency") {
        const code = o.currencyDisplay === "code" || o.currencyDisplay === "name";
        symbol = code
          ? o.currency
          : o.currencyDisplay === "narrowSymbol"
            ? (n.cn[o.currency] ?? n.cs[o.currency] ?? o.currency)
            : (n.cs[o.currency] ?? o.currency);
        const pair = code ? n.cc : n.c;
        const accounting = o.currencySign === "accounting" && !code;
        template =
          sign === "-" ? (accounting ? n.ac[1] : pair[1]) : sign === "+" ? pair[1] : accounting ? n.ac[0] : pair[0];
      } else if (o.style === "percent") {
        template = n.pc[sign ? 1 : 0];
      } else {
        template = sign ? "{-}{n}" : "{n}";
      }
      const parts = [];
      const list = parsed(template);
      list.forEach((piece, i) => {
        if (typeof piece === "string") return parts.push({ type: "literal", value: piece });
        switch (piece.token) {
          case "n":
            return parts.push(...digits);
          case "-":
          case "+":
            return parts.push(sign === "+" ? { type: "plusSign", value: n.pl } : { type: "minusSign", value: n.m });
          case "%":
            return parts.push({ type: "percentSign", value: n.pcs });
          case "s": {
            // CLDR currency spacing: a letter-like symbol next to the digits gets a no-break space.
            const numeric = !number.special;
            const before = numeric && list[i - 1]?.token === "n";
            const after = numeric && list[i + 1]?.token === "n";
            if (before && !SYMBOL.test(symbol[0])) parts.push({ type: "literal", value: " " });
            parts.push({ type: "currency", value: symbol });
            if (after && !SYMBOL.test(symbol[symbol.length - 1])) parts.push({ type: "literal", value: " " });
            return;
          }
        }
      });
      if (o.style === "unit") parts.push({ type: "literal", value: " " }, { type: "unit", value: o.unit });
      return parts;
    }

    get format() {
      const bound = (value) =>
        this.#parts(value)
          .map((p) => p.value)
          .join("");
      Object.defineProperty(this, "format", { value: bound });
      return bound;
    }
    formatToParts(value) {
      return this.#parts(value);
    }
    formatRange(start, end) {
      return `${this.format(start)}–${this.format(end)}`;
    }
    resolvedOptions() {
      return { ...this.#o };
    }
    static supportedLocalesOf(locales) {
      return supportedLocalesOf(locales);
    }
  }

  // ------------------------------------------------------------------------------------------------ plurals

  const between = (x, a, b) => x >= a && x <= b && Number.isInteger(x);
  const among = (x, list) => list.includes(x);
  const millions = ({ i, v }) => i !== 0 && i % 1000000 === 0 && v === 0;
  const CARDINAL = {
    one: (o) => (o.i === 1 && o.v === 0 ? "one" : "other"),
    oneN: (o) => (o.n === 1 ? "one" : "other"),
    da: (o) => (o.n === 1 || (o.t !== 0 && (o.i === 0 || o.i === 1)) ? "one" : "other"),
    es: (o) => (o.n === 1 ? "one" : millions(o) ? "many" : "other"),
    fr: (o) => (o.i === 0 || o.i === 1 ? "one" : millions(o) ? "many" : "other"),
    pt: (o) => (between(o.i, 0, 1) ? "one" : millions(o) ? "many" : "other"),
    romance: (o) => (o.i === 1 && o.v === 0 ? "one" : millions(o) ? "many" : "other"),
    hi: (o) => (o.i === 0 || o.n === 1 ? "one" : "other"),
    cs: ({ i, v }) => (i === 1 && v === 0 ? "one" : between(i, 2, 4) && v === 0 ? "few" : v !== 0 ? "many" : "other"),
    pl: ({ i, v }) => {
      if (i === 1 && v === 0) return "one";
      if (v === 0 && between(i % 10, 2, 4) && !between(i % 100, 12, 14)) return "few";
      if (v === 0 && ((i !== 1 && between(i % 10, 0, 1)) || between(i % 10, 5, 9) || between(i % 100, 12, 14)))
        return "many";
      return "other";
    },
    ru: ({ i, v }) => {
      if (v === 0 && i % 10 === 1 && i % 100 !== 11) return "one";
      if (v === 0 && between(i % 10, 2, 4) && !between(i % 100, 12, 14)) return "few";
      if (v === 0 && (i % 10 === 0 || between(i % 10, 5, 9) || between(i % 100, 11, 14))) return "many";
      return "other";
    },
    hr: ({ i, v, f }) => {
      if ((v === 0 && i % 10 === 1 && i % 100 !== 11) || (f % 10 === 1 && f % 100 !== 11)) return "one";
      if (
        (v === 0 && between(i % 10, 2, 4) && !between(i % 100, 12, 14)) ||
        (between(f % 10, 2, 4) && !between(f % 100, 12, 14))
      )
        return "few";
      return "other";
    },
    sl: ({ i, v }) => {
      if (v === 0 && i % 100 === 1) return "one";
      if (v === 0 && i % 100 === 2) return "two";
      if ((v === 0 && between(i % 100, 3, 4)) || v !== 0) return "few";
      return "other";
    },
    ro: ({ n, i, v }) => {
      if (i === 1 && v === 0) return "one";
      if (v !== 0 || n === 0 || (n !== 1 && between(n % 100, 1, 19))) return "few";
      return "other";
    },
    lv: ({ n, v, f }) => {
      if (n % 10 === 0 || between(n % 100, 11, 19) || (v === 2 && between(f % 100, 11, 19))) return "zero";
      if ((n % 10 === 1 && n % 100 !== 11) || (v === 2 && f % 10 === 1 && f % 100 !== 11) || (v !== 2 && f % 10 === 1))
        return "one";
      return "other";
    },
    lt: ({ n, f }) => {
      if (n % 10 === 1 && !between(n % 100, 11, 19)) return "one";
      if (between(n % 10, 2, 9) && !between(n % 100, 11, 19)) return "few";
      if (f !== 0) return "many";
      return "other";
    },
    ga: ({ n }) =>
      n === 1 ? "one" : n === 2 ? "two" : between(n, 3, 6) ? "few" : between(n, 7, 10) ? "many" : "other",
    mt: ({ n }) =>
      n === 1
        ? "one"
        : n === 2
          ? "two"
          : n === 0 || between(n % 100, 3, 10)
            ? "few"
            : between(n % 100, 11, 19)
              ? "many"
              : "other",
    none: () => "other",
  };
  const CARDINAL_BY_LANGUAGE = {
    en: "one",
    de: "one",
    nl: "one",
    sv: "one",
    da: "da",
    fi: "one",
    et: "one",
    el: "oneN",
    bg: "oneN",
    hu: "oneN",
    tr: "oneN",
    nb: "oneN",
    it: "romance",
    ca: "romance",
    es: "es",
    fr: "fr",
    pt: "pt",
    hi: "hi",
    cs: "cs",
    sk: "cs",
    pl: "pl",
    ru: "ru",
    uk: "ru",
    hr: "hr",
    sl: "sl",
    ro: "ro",
    lv: "lv",
    lt: "lt",
    ga: "ga",
    mt: "mt",
    ja: "none",
    zh: "none",
    ko: "none",
  };
  const ORDINAL_BY_LANGUAGE = {
    en: ({ n }) =>
      n % 10 === 1 && n % 100 !== 11
        ? "one"
        : n % 10 === 2 && n % 100 !== 12
          ? "two"
          : n % 10 === 3 && n % 100 !== 13
            ? "few"
            : "other",
    fr: ({ n }) => (n === 1 ? "one" : "other"),
    it: ({ n }) => (among(n, [11, 8, 80, 800]) ? "many" : "other"),
    hu: ({ n }) => (n === 1 || n === 5 ? "one" : "other"),
    sv: ({ n }) => (among(n % 10, [1, 2]) && !among(n % 100, [11, 12]) ? "one" : "other"),
    ca: ({ n }) => (n === 1 || n === 3 ? "one" : n === 2 ? "two" : n === 4 ? "few" : "other"),
    ro: ({ n }) => (n === 1 ? "one" : "other"),
    ga: ({ n }) => (n === 1 ? "one" : "other"),
    hi: ({ n }) => (n === 1 ? "one" : n === 2 || n === 3 ? "two" : n === 4 ? "few" : n === 6 ? "many" : "other"),
    el: () => "other",
    lt: () => "other",
    uk: ({ n }) => (n % 10 === 3 && n % 100 !== 13 ? "few" : "other"),
  };

  function operands(text) {
    const [int, frac = ""] = text.split(".");
    const i = Number(int);
    return { n: Number(text), i, v: frac.length, f: frac ? Number(frac) : 0, t: Number(frac.replace(/0+$/, "") || 0) };
  }

  class PluralRules {
    #o;
    #categories;
    #rule;
    #number;
    constructor(locales, options) {
      const o = objectOf(options);
      const { locale, tag } = resolve(locales);
      const type = option(o, "type", ["cardinal", "ordinal"], "cardinal");
      this.#categories = load(tag).pc[type === "ordinal" ? 1 : 0];
      const language = tag.split("-")[0];
      this.#rule =
        type === "ordinal"
          ? (ORDINAL_BY_LANGUAGE[language] ?? (() => "other"))
          : tag === "pt-PT"
            ? CARDINAL.romance
            : CARDINAL[CARDINAL_BY_LANGUAGE[language] ?? "one"];
      this.#number = new NumberFormat("en", {
        useGrouping: false,
        minimumIntegerDigits: o.minimumIntegerDigits,
        minimumFractionDigits: o.minimumFractionDigits,
        maximumFractionDigits: o.maximumFractionDigits,
        minimumSignificantDigits: o.minimumSignificantDigits,
        maximumSignificantDigits: o.maximumSignificantDigits,
      });
      const resolved = this.#number.resolvedOptions();
      this.#o = {
        locale,
        type,
        minimumIntegerDigits: resolved.minimumIntegerDigits,
        ...(resolved.minimumSignificantDigits === undefined
          ? {
              minimumFractionDigits: resolved.minimumFractionDigits,
              maximumFractionDigits: resolved.maximumFractionDigits,
            }
          : {
              minimumSignificantDigits: resolved.minimumSignificantDigits,
              maximumSignificantDigits: resolved.maximumSignificantDigits,
            }),
        pluralCategories: this.#categories,
        roundingIncrement: 1,
        roundingMode: "halfExpand",
        roundingPriority: "auto",
        trailingZeroDisplay: "auto",
      };
    }
    select(value) {
      const number = Number(value);
      if (!Number.isFinite(number)) return "other";
      return this.#rule(operands(this.#number.format(Math.abs(number)).replace(/^-/, "")));
    }
    resolvedOptions() {
      return { ...this.#o, pluralCategories: [...this.#o.pluralCategories] };
    }
    static supportedLocalesOf(locales) {
      return supportedLocalesOf(locales);
    }
  }

  // -------------------------------------------------------------------------------------------------- dates

  const UTC_ZONES = new Set([
    "UTC",
    "ETC/UTC",
    "GMT",
    "ETC/GMT",
    "ETC/UCT",
    "UCT",
    "ETC/ZULU",
    "ZULU",
    "ETC/UNIVERSAL",
    "UNIVERSAL",
  ]);
  const LOCAL_ZONE = host.timeZone();
  let warnedZone = false;

  function zoneOf(value) {
    if (value === undefined) return LOCAL_ZONE;
    const zone = String(value);
    if (UTC_ZONES.has(zone.toUpperCase())) return "UTC";
    if (zone === LOCAL_ZONE) return zone;
    if (!/^[A-Za-z_+\-/0-9]+$/.test(zone)) throw new RangeError(`Invalid time zone specified: ${zone}`);
    if (!warnedZone) {
      warnedZone = true;
      console.warn(`Intl on the server knows only UTC and the server's zone; ${zone} is formatted in ${LOCAL_ZONE}`);
    }
    return zone;
  }

  const SHORT = { numeric: "n", "2-digit": "2", short: "s", long: "l", narrow: "x" };
  const FIELDS = ["weekday", "year", "month", "day", "hour", "minute", "second"];
  const fieldKey = (o, fields) =>
    fields
      .filter((f) => o[f])
      .map((f) => f[0] + (f === "minute" ? "i" : "") + SHORT[o[f]])
      .join("");
  const STYLES = ["full", "long", "medium", "short"];

  class DateTimeFormat {
    #o;
    #data;
    constructor(locales, options, defaults = "date", required = "date") {
      const o = objectOf(options);
      const { locale, tag } = resolve(locales);
      this.#data = load(tag).d;
      const resolved = { locale, calendar: "gregory", numberingSystem: "latn", timeZone: zoneOf(o.timeZone) };
      const hour12 = o.hour12 === undefined ? undefined : Boolean(o.hour12);
      const hourCycle = option(o, "hourCycle", ["h11", "h12", "h23", "h24"], undefined);
      const dateStyle = option(o, "dateStyle", STYLES, undefined);
      const timeStyle = option(o, "timeStyle", STYLES, undefined);
      const fields = {};
      fields.weekday = option(o, "weekday", ["narrow", "short", "long"], undefined);
      fields.year = option(o, "year", ["2-digit", "numeric"], undefined);
      fields.month = option(o, "month", ["2-digit", "numeric", "narrow", "short", "long"], undefined);
      fields.day = option(o, "day", ["2-digit", "numeric"], undefined);
      fields.hour = option(o, "hour", ["2-digit", "numeric"], undefined);
      fields.minute = option(o, "minute", ["2-digit", "numeric"], undefined);
      fields.second = option(o, "second", ["2-digit", "numeric"], undefined);
      const any = FIELDS.some((f) => fields[f]);
      if ((dateStyle || timeStyle) && any)
        throw new TypeError("Can't set option dateStyle/timeStyle with other date-time fields");
      if (!any && !dateStyle && !timeStyle) {
        const needsDate = required === "date" || required === "any";
        const needsTime = required === "time" || required === "any";
        if ((defaults === "date" || defaults === "all") && needsDate)
          Object.assign(fields, { year: "numeric", month: "numeric", day: "numeric" });
        if ((defaults === "time" || defaults === "all") && needsTime)
          Object.assign(fields, { hour: "numeric", minute: "numeric", second: "numeric" });
      }
      const hasHour = fields.hour || timeStyle;
      if (hasHour) {
        const cycle = hour12 !== undefined ? this.#data.hc[hour12 ? 0 : 1] : (hourCycle ?? this.#data.hc[2]);
        resolved.hourCycle = cycle;
        resolved.hour12 = cycle === "h11" || cycle === "h12";
      }
      for (const f of FIELDS) {
        if (fields[f]) resolved[f] = fields[f];
      }
      if (dateStyle) resolved.dateStyle = dateStyle;
      if (timeStyle) resolved.timeStyle = timeStyle;
      // ICU prints minutes and seconds next to an hour with two digits.
      if (resolved.minute && resolved.hour) resolved.minute = "2-digit";
      if (resolved.second && resolved.minute) resolved.second = "2-digit";
      this.#o = resolved;
      this.#pattern = this.#build(fields, dateStyle, timeStyle, hour12 !== undefined || hourCycle !== undefined);
    }

    #pattern;

    #build(fields, dateStyle, timeStyle, explicitCycle) {
      const d = this.#data;
      const suffix = this.#o.hour12 ? "h12" : "h23";
      if (dateStyle || timeStyle) {
        const time =
          timeStyle &&
          d.patterns[
            "T" +
              timeStyle +
              (explicitCycle || this.#o.hour12 !== (d.hc[2] === "h12" || d.hc[2] === "h11") ? suffix : "")
          ];
        const date = dateStyle && d.patterns["D" + dateStyle];
        if (date && time) return d.j[dateStyle].replace("{1}", date).replace("{0}", time);
        return date || time;
      }
      const dateKey = fieldKey(fields, ["weekday", "year", "month", "day"]);
      const timeKey = fieldKey(fields, ["hour", "minute", "second"]);
      const date = dateKey && d.patterns[dateKey];
      const time = timeKey && d.patterns[timeKey + suffix];
      if (date && time) {
        const width =
          fields.weekday === "long" && fields.month === "long"
            ? "w"
            : fields.month === "long"
              ? "l"
              : fields.month === "short"
                ? "s"
                : "n";
        return d.j[width].replace("{1}", date).replace("{0}", time);
      }
      return date || time || "";
    }

    #fields(value) {
      const time = value === undefined ? Date.now() : value instanceof Date ? value.getTime() : Number(value);
      if (!Number.isFinite(time)) throw new RangeError("Invalid time value");
      const date = new Date(time);
      const utc = this.#o.timeZone === "UTC";
      return {
        year: utc ? date.getUTCFullYear() : date.getFullYear(),
        month: utc ? date.getUTCMonth() : date.getMonth(),
        day: utc ? date.getUTCDate() : date.getDate(),
        weekday: utc ? date.getUTCDay() : date.getDay(),
        hour: utc ? date.getUTCHours() : date.getHours(),
        minute: utc ? date.getUTCMinutes() : date.getMinutes(),
        second: utc ? date.getUTCSeconds() : date.getSeconds(),
        offset: utc ? 0 : -date.getTimezoneOffset(),
      };
    }

    #parts(value) {
      const d = this.#data;
      const v = this.#fields(value);
      const pad = (n, two) => (two ? String(n).padStart(2, "0") : String(n));
      const list = (field, name) => d[field][name] ?? d[field][name[0] + "f"];
      const cycle = this.#o.hourCycle;
      return parsed(this.#pattern).map((piece) => {
        if (typeof piece === "string") return { type: "literal", value: piece };
        const [token, form] = piece.token.split(":");
        switch (token) {
          case "y":
            return { type: "year", value: form === "2" ? pad(v.year % 100, true) : String(v.year) };
          case "M":
            return {
              type: "month",
              value: form === "n" || form === "2" ? pad(v.month + 1, form === "2") : list("M", form)[v.month],
            };
          case "d":
            return { type: "day", value: pad(v.day, form === "2") };
          case "E":
            return { type: "weekday", value: list("E", form)[v.weekday] };
          case "h": {
            const hour =
              cycle === "h12"
                ? v.hour % 12 || 12
                : cycle === "h11"
                  ? v.hour % 12
                  : cycle === "h24"
                    ? v.hour || 24
                    : v.hour;
            return { type: "hour", value: pad(hour, form === "2") };
          }
          case "mi":
            return { type: "minute", value: pad(v.minute, form === "2") };
          case "s":
            return { type: "second", value: pad(v.second, form === "2") };
          case "a":
            return { type: "dayPeriod", value: d.a[v.hour < 12 ? 0 : 1] };
          case "b":
            return { type: "dayPeriod", value: d.b[v.hour] };
          case "z": {
            if (v.offset === 0) return { type: "timeZoneName", value: d.utc[form === "l" ? 1 : 0] };
            const sign = v.offset < 0 ? "-" : "+";
            const hours = Math.floor(Math.abs(v.offset) / 60);
            const minutes = Math.abs(v.offset) % 60;
            return { type: "timeZoneName", value: `GMT${sign}${hours}${minutes ? ":" + pad(minutes, true) : ""}` };
          }
          default:
            return { type: "literal", value: "" };
        }
      });
    }

    get format() {
      const bound = (value) =>
        this.#parts(value)
          .map((p) => p.value)
          .join("");
      Object.defineProperty(this, "format", { value: bound });
      return bound;
    }
    formatToParts(value) {
      return this.#parts(value);
    }
    formatRange(start, end) {
      const a = this.format(start);
      const b = this.format(end);
      return a === b ? a : `${a} – ${b}`;
    }
    resolvedOptions() {
      return { ...this.#o };
    }
    static supportedLocalesOf(locales) {
      return supportedLocalesOf(locales);
    }
  }

  // ----------------------------------------------------------------------------------- relative time, lists

  const UNITS = ["year", "quarter", "month", "week", "day", "hour", "minute", "second"];

  class RelativeTimeFormat {
    #o;
    #data;
    #number;
    #plural;
    constructor(locales, options) {
      const o = objectOf(options);
      const { locale, tag } = resolve(locales);
      this.#data = load(tag).r;
      this.#o = {
        locale,
        style: option(o, "style", ["long", "short", "narrow"], "long"),
        numeric: option(o, "numeric", ["always", "auto"], "always"),
        numberingSystem: "latn",
      };
      this.#number = new NumberFormat(locale);
      this.#plural = new PluralRules(locale);
    }
    formatToParts(value, unit) {
      const number = Number(value);
      if (!Number.isFinite(number)) throw new RangeError("Invalid value");
      const name = String(unit).replace(/s$/, "");
      if (!UNITS.includes(name)) throw new RangeError(`Invalid unit argument for format() '${unit}'`);
      const entry = this.#data[`${name}:${this.#o.style[0]}`];
      if (this.#o.numeric === "auto" && entry.a[String(number)] !== undefined && !Object.is(number, -0)) {
        return [{ type: "literal", value: entry.a[String(number)] }];
      }
      const past = number < 0 || Object.is(number, -0);
      const absolute = Math.abs(number);
      const patterns = entry[past ? "p" : "f"];
      const pattern = patterns[this.#plural.select(absolute)] ?? patterns.other;
      const parts = [];
      for (const piece of parsed(pattern)) {
        if (typeof piece === "string") parts.push({ type: "literal", value: piece });
        else parts.push(...this.#number.formatToParts(absolute).map((p) => ({ ...p, unit: name })));
      }
      return parts;
    }
    format(value, unit) {
      return this.formatToParts(value, unit)
        .map((p) => p.value)
        .join("");
    }
    resolvedOptions() {
      return { ...this.#o };
    }
    static supportedLocalesOf(locales) {
      return supportedLocalesOf(locales);
    }
  }

  class ListFormat {
    #o;
    #data;
    constructor(locales, options) {
      const o = objectOf(options);
      const { locale, tag } = resolve(locales);
      this.#o = {
        locale,
        type: option(o, "type", ["conjunction", "disjunction", "unit"], "conjunction"),
        style: option(o, "style", ["long", "short", "narrow"], "long"),
      };
      this.#data = load(tag).l[`${this.#o.type[0]}:${this.#o.style[0]}`];
    }
    formatToParts(items) {
      const list = Array.from(items, (item) => {
        if (typeof item !== "string") throw new TypeError("Iterable yielded a non-string value");
        return item;
      });
      const [pair, start, middle, end] = this.#data;
      const parts = [];
      list.forEach((item, i) => {
        if (i > 0) {
          const glue = list.length === 2 ? pair : i === 1 ? start : i === list.length - 1 ? end : middle;
          parts.push({ type: "literal", value: glue });
        }
        parts.push({ type: "element", value: item });
      });
      return parts;
    }
    format(items) {
      return this.formatToParts(items)
        .map((p) => p.value)
        .join("");
    }
    resolvedOptions() {
      return { ...this.#o };
    }
    static supportedLocalesOf(locales) {
      return supportedLocalesOf(locales);
    }
  }

  // ---------------------------------------------------------------------------------------------- collation

  const strip = (text) => text.normalize("NFD").replace(/\p{M}/gu, "");

  class Collator {
    #o;
    constructor(locales, options) {
      const o = objectOf(options);
      const { locale } = resolve(locales);
      const usage = option(o, "usage", ["sort", "search"], "sort");
      this.#o = {
        locale,
        usage,
        sensitivity: option(o, "sensitivity", ["base", "accent", "case", "variant"], "variant"),
        ignorePunctuation: Boolean(o.ignorePunctuation),
        collation: "default",
        numeric: Boolean(o.numeric),
        caseFirst: option(o, "caseFirst", ["upper", "lower", "false"], "false"),
      };
    }
    get compare() {
      const o = this.#o;
      const prepare = (text) => {
        let out = String(text);
        if (o.ignorePunctuation) out = out.replace(/[\p{P}\p{Z}]/gu, "");
        return out;
      };
      const levels = (text) => [strip(text).toLowerCase(), text.toLowerCase(), text];
      const compareText = (a, b) => {
        if (!o.numeric) return a < b ? -1 : a > b ? 1 : 0;
        const split = (s) => s.match(/\d+|\D+/g) ?? [];
        const x = split(a);
        const y = split(b);
        for (let i = 0; i < Math.min(x.length, y.length); i++) {
          if (/^\d/.test(x[i]) && /^\d/.test(y[i])) {
            const diff = Number(x[i]) - Number(y[i]);
            if (diff) return diff < 0 ? -1 : 1;
          } else if (x[i] !== y[i]) return x[i] < y[i] ? -1 : 1;
        }
        return x.length - y.length < 0 ? -1 : x.length > y.length ? 1 : 0;
      };
      const depth = { base: 1, accent: 2, case: 1, variant: 3 }[o.sensitivity];
      const bound = (a, b) => {
        const x = levels(prepare(a));
        const y = levels(prepare(b));
        for (let level = 0; level < depth; level++) {
          const result = compareText(x[level], y[level]);
          if (result) return result;
        }
        if (o.sensitivity === "case") {
          const result = compareText(strip(prepare(a)), strip(prepare(b)));
          if (result) return -result;
        }
        if (depth === 3) {
          // Lower case sorts first, as in ICU's default tertiary order.
          const result = compareText(x[2], y[2]);
          return -result;
        }
        return 0;
      };
      Object.defineProperty(this, "compare", { value: bound });
      return bound;
    }
    resolvedOptions() {
      return { ...this.#o };
    }
    static supportedLocalesOf(locales) {
      return supportedLocalesOf(locales);
    }
  }

  class Locale {
    #tag;
    constructor(tag) {
      this.#tag = canonical(String(tag));
    }
    get baseName() {
      return this.#tag;
    }
    get language() {
      return this.#tag.split("-")[0];
    }
    get region() {
      return this.#tag.split("-").find((p, i) => i > 0 && (p.length === 2 || /^\d{3}$/.test(p)));
    }
    get script() {
      return this.#tag.split("-").find((p, i) => i > 0 && p.length === 4);
    }
    maximize() {
      return new Locale(match(this.#tag) ?? this.#tag);
    }
    minimize() {
      return new Locale(this.language);
    }
    toString() {
      return this.#tag;
    }
  }

  g.Intl = {
    NumberFormat,
    DateTimeFormat,
    PluralRules,
    RelativeTimeFormat,
    ListFormat,
    Collator,
    Locale,
    getCanonicalLocales: (locales) => requested(locales),
    supportedValuesOf: (key) => (key === "currency" ? Object.keys(meta.digits) : key === "timeZone" ? ["UTC"] : []),
  };
  // `Intl.DateTimeFormat()` and friends also work without `new`.
  for (const name of ["NumberFormat", "DateTimeFormat", "Collator"]) {
    const Class = g.Intl[name];
    const callable = function (locales, options) {
      return new Class(locales, options);
    };
    callable.prototype = Class.prototype;
    callable.supportedLocalesOf = Class.supportedLocalesOf;
    Object.defineProperty(callable, Symbol.hasInstance, { value: (value) => value instanceof Class });
    g.Intl[name] = callable;
  }

  const define = (target, name, value) =>
    Object.defineProperty(target, name, { value, writable: true, configurable: true, enumerable: false });
  define(Number.prototype, "toLocaleString", function (locales, options) {
    return new NumberFormat(locales, options).format(this.valueOf());
  });
  if (typeof BigInt === "function") {
    define(BigInt.prototype, "toLocaleString", function (locales, options) {
      return new NumberFormat(locales, options).format(this.valueOf());
    });
  }
  const dateMethod = (defaults, required) =>
    function (locales, options) {
      if (Number.isNaN(this.getTime())) return "Invalid Date";
      return new DateTimeFormat(locales, options, defaults, required).format(this);
    };
  define(Date.prototype, "toLocaleString", dateMethod("all", "any"));
  define(Date.prototype, "toLocaleDateString", dateMethod("date", "date"));
  define(Date.prototype, "toLocaleTimeString", dateMethod("time", "time"));
  define(String.prototype, "localeCompare", function (that, locales, options) {
    return new Collator(locales, options).compare(String(this), String(that));
  });
})();
