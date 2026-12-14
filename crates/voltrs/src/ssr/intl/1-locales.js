// Intl for the server runtime. QuickJS has no Intl, so React would print numbers and dates differently on
// the server than in the browser and hydration would not match. This implements the common parts of
// NumberFormat, DateTimeFormat, PluralRules, RelativeTimeFormat, ListFormat and Collator from CLDR data
// generated out of ICU (scripts/intl-data.mjs); `__volt_host.intl(tag)` hands out one locale at a time.
// Locale matching, option reading and pattern parsing.
// A fragment of the intl script: ssr/mod.rs joins the files of this folder in order inside one
// function, so they share its scope.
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
