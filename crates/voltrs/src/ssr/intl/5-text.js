// RelativeTimeFormat, ListFormat, Collator, Locale and the Intl global.
// A fragment of the intl script: ssr/mod.rs joins the files of this folder in order inside one
// function, so they share its scope.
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
