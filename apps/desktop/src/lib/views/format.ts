// Dates, times and numbers through the platform's Intl. Records carry wall-clock strings, so format them as UTC.
const utc = (date: string, time = "00:00") => new Date(`${date}T${time}:00Z`);

export const formatDate = (locale: string, date: string, options: Intl.DateTimeFormatOptions = { weekday: "short", day: "numeric", month: "short" }) =>
  new Intl.DateTimeFormat(locale, { ...options, timeZone: "UTC" }).format(utc(date));
export const formatTime = (locale: string, time: string) =>
  new Intl.DateTimeFormat(locale, { hour: "2-digit", minute: "2-digit", timeZone: "UTC" }).format(utc("2000-01-01", time));
export const addDays = (date: string, days: number) => {
  const next = utc(date);
  next.setUTCDate(next.getUTCDate() + days);
  return next.toISOString().slice(0, 10);
};
/** The date to ask for after a week step: from what was last asked for, not from the last answer. */
export const stepDate = (asked: string | undefined, today: string, days: number) => addDays(asked ?? today, days);
export const inDays = (locale: string, days: number) => new Intl.RelativeTimeFormat(locale, { numeric: "auto" }).format(days, "day");
/** Whole minutes, rounded up: "25 min", "1 h 5 min", "2 days". */
export function formatDuration(locale: string, ms: number) {
  const minutes = Math.max(0, Math.ceil(ms / 60000));
  const unit = (value: number, name: string) =>
    // British English writes "25 mins"; the design says "25 min".
    new Intl.NumberFormat(locale.startsWith("en") ? "en-US" : locale, { style: "unit", unit: name, unitDisplay: "short" }).format(value);
  if (minutes >= 48 * 60) return unit(Math.floor(minutes / 1440), "day");
  if (minutes < 60) return unit(minutes, "minute");
  return `${unit(Math.floor(minutes / 60), "hour")}${minutes % 60 ? ` ${unit(minutes % 60, "minute")}` : ""}`;
}
export const formatHundredths = (locale: string, value: number) =>
  new Intl.NumberFormat(locale, { maximumFractionDigits: 2 }).format(value / 100);
/** "9 days"; today and tomorrow by their names. */
export const formatDays = (locale: string, days: number) =>
  days < 2 ? inDays(locale, days) : new Intl.NumberFormat(locale, { style: "unit", unit: "day", unitDisplay: "long" }).format(days);
/** For the start of a line: "Utorok 13. októbra". */
export const upperFirst = (locale: string, text: string) => text.replace(/^./u, (first) => first.toLocaleUpperCase(locale));
