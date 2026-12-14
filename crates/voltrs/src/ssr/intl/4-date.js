// DateTimeFormat.
// A fragment of the intl script: ssr/mod.rs joins the files of this folder in order inside one
// function, so they share its scope.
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
