// PluralRules.
// A fragment of the intl script: ssr/mod.rs joins the files of this folder in order inside one
// function, so they share its scope.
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
