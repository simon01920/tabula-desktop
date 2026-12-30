// Pure translation: ICU plural categories through Intl.PluralRules, and the mobile catalogue's %@ / %lld placeholders.
import mobile from "./mobile.json" with { type: "json" };
import desktop from "./desktop.json" with { type: "json" };

export type Locale = "en" | "sk";
type Text = string | Partial<Record<Intl.LDMLPluralRule, string>>;
const texts = { ...mobile, ...desktop } as Record<string, Record<Locale, Text>>;

export const has = (key: string) => key in texts;

/** A plural text is chosen by the first argument. An unknown key is shown as it is. */
export function translate(locale: Locale, key: string, ...args: (string | number)[]): string {
  const text = texts[key]?.[locale] ?? key;
  const form =
    typeof text === "string"
      ? text
      : (text[new Intl.PluralRules(locale).select(Number(args[0]))] ?? text.other ?? key);
  let next = 0;
  return form.replace(/%(?:(\d+)\$)?(?:lld|@)/g, (match, position) => {
    const value = args[position ? Number(position) - 1 : next++];
    return value === undefined ? match : typeof value === "number" ? value.toLocaleString(locale) : value;
  });
}
