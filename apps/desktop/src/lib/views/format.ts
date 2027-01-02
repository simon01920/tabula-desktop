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
export const formatHundredths = (locale: string, value: number, least = 0) =>
  new Intl.NumberFormat(locale, { minimumFractionDigits: least, maximumFractionDigits: 2 }).format(value / 100);
/** "," or ".", as the region writes a decimal number. */
export const decimalSign = (locale: string) => new Intl.NumberFormat(locale).formatToParts(1.5).find((part) => part.type === "decimal")?.value ?? ".";
/** "9 days"; today and tomorrow by their names. */
export const formatDays = (locale: string, days: number) =>
  days < 2 ? inDays(locale, days) : new Intl.NumberFormat(locale, { style: "unit", unit: "day", unitDisplay: "long" }).format(days);
/** For the start of a line: "Utorok 13. októbra". */
export const upperFirst = (locale: string, text: string) => text.replace(/^./u, (first) => first.toLocaleUpperCase(locale));
/** "12 to 16 October", "26 October to 1 November". */
export function formatRange(locale: string, from: string, to: string) {
  const options: Intl.DateTimeFormatOptions = { day: "numeric", month: "long" };
  if (/^(sk|cs)/.test(locale)) {
    // Their own range pattern writes the month as a number.
    const start = formatDate(locale, from, from.slice(0, 7) === to.slice(0, 7) ? { day: "numeric" } : options);
    return `${start} – ${formatDate(locale, to, options)}`;
  }
  const text = new Intl.DateTimeFormat(locale, { ...options, timeZone: "UTC" }).formatRange(utc(from), utc(to));
  return locale.startsWith("en") ? text.replace(/\s*–\s*/, " to ") : text;
}
/** A moment on this computer's clock: its day ("yesterday", "1 March") and its time. */
export function formatMoment(locale: string, at: number, now: number): [day: string, time: string] {
  const day = (time: number) => new Date(time).setHours(0, 0, 0, 0);
  const days = Math.round((day(at) - day(now)) / 86_400_000);
  const date = new Intl.DateTimeFormat(locale, { day: "numeric", month: "long" }).format(at);
  return [days === 0 || days === -1 ? inDays(locale, days) : date, new Intl.DateTimeFormat(locale, { hour: "2-digit", minute: "2-digit" }).format(at)];
}
/** Whole days from one date to another. */
export const daysBetween = (from: string, to: string) => Math.round((utc(to).getTime() - utc(from).getTime()) / 86_400_000);
