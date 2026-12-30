// Pure translation: ICU plural categories through Intl.PluralRules, and the mobile catalogue's %@ / %lld placeholders.
import mobile from "./mobile.json" with { type: "json" };
import desktop from "./desktop.json" with { type: "json" };

/** The mobile app's thirteen languages, each with its own name and the region used when the system's differs. */
export const languages = {
  en: ["English", "en-GB"],
  sk: ["Slovenčina", "sk-SK"],
  cs: ["Čeština", "cs-CZ"],
  de: ["Deutsch", "de-DE"],
  fr: ["Français", "fr-FR"],
  hu: ["Magyar", "hu-HU"],
  ja: ["日本語", "ja-JP"],
  pl: ["Polski", "pl-PL"],
  ro: ["Română", "ro-RO"],
  sr: ["Српски", "sr-Cyrl-RS"],
  "sr-Latn": ["Srpski", "sr-Latn-RS"],
  uk: ["Українська", "uk-UA"],
  "zh-Hans": ["简体中文", "zh-Hans-CN"],
} as const;
export type Locale = keyof typeof languages;
export const isLocale = (value: unknown): value is Locale => typeof value === "string" && Object.hasOwn(languages, value);

/** The language of one system tag, if we have it. Script decides for Serbian and Chinese (zh-TW is not Simplified). */
export function supported(tag: string): Locale | undefined {
  const { language, script } = new Intl.Locale(tag).maximize();
  if (language === "sr") return script === "Latn" ? "sr-Latn" : "sr";
  if (language === "zh") return script === "Hans" ? "zh-Hans" : undefined;
  return isLocale(language) ? language : undefined;
}
export const pickLocale = (tags: readonly string[]): Locale => tags.map(supported).find(Boolean) ?? "en";

export type Text = string | Partial<Record<Intl.LDMLPluralRule, string>>;
/** `untranslated`: languages that hold a copy of the English text. `review`: proposals nobody has checked. */
export type Entry = Partial<Record<Locale, Text>> & { en: Text; untranslated?: string[]; review?: string[] };
export const texts = { ...mobile, ...desktop } as Record<string, Entry>;

export const has = (key: string) => key in texts;

/** Desktop error codes whose text the mobile catalogue has under its own key; the rest are `error.<code>`. */
export function errorKey(code: string) {
  const mobileKey: Record<string, string> = {
    storageDamaged: "store.problem.unrecoverable.title",
    storageUnavailable: "store.problem.other.title",
    invalidArgument: "share.error.failed",
  };
  const key = mobileKey[code] ?? `error.${code}`;
  return has(key) ? key : "store.problem.other.title";
}

/** The region's first day of the week, 1 = Monday to 7 = Sunday. The mobile setting wins when the data has one. */
// shortcut: nothing sends this yet (the core assumes Monday); the commands must take it, see parity row P-123.
export function firstWeekday(tag: string): number {
  type Week = { firstDay: number };
  const locale = new Intl.Locale(tag) as Intl.Locale & { getWeekInfo?: () => Week; weekInfo?: Week };
  return (locale.getWeekInfo?.() ?? locale.weekInfo)?.firstDay ?? 1;
}

/** A plural text is chosen by the first argument. An unknown key is shown as it is. */
export function translate(locale: Locale, key: string, ...args: (string | number)[]): string {
  const entry = texts[key];
  // An English stand-in follows English plural rules: Ukrainian would pick "one" for 21.
  const rules = entry?.untranslated?.includes(locale) ? "en" : locale;
  const text = entry?.[locale] ?? entry?.en ?? key;
  const form =
    typeof text === "string" ? text : (text[new Intl.PluralRules(rules).select(Number(args[0]))] ?? text.other ?? key);
  let next = 0;
  return form.replace(/%(?:(\d+)\$)?(?:lld|@)/g, (match, position) => {
    const value = args[position ? Number(position) - 1 : next++];
    return value === undefined ? match : typeof value === "number" ? value.toLocaleString(locale) : value;
  });
}
