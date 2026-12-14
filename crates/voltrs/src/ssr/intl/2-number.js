// NumberFormat.
// A fragment of the intl script: ssr/mod.rs joins the files of this folder in order inside one
// function, so they share its scope.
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
