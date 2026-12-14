// DateTimeFormat data: month and weekday names and the patterns of every field combination.
import { DATES, DATE_FIELDS, PATTERN_KEYS, TIME_FIELDS, UTC, combinations, escape, key } from "./shared.mjs";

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

/** Turns formatted parts into a pattern like "{d:n}. {M:lf} {y:n}", checked against both reference dates. */
function pattern(locale, options, lists, zones, periods, flexible) {
  const format = new Intl.DateTimeFormat(locale, { timeZone: UTC, ...options });
  const [first, second] = DATES.map((d) => format.formatToParts(d));
  // Two-digit fields show as such in either date (16:05 hides a padded hour, 09:08 shows it).
  const padded = (index) => [first[index], second[index]].some((p) => p && /^0\d$/.test(p.value));
  const tokens = first.map((part, index) => {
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

export function dateData(locale) {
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
