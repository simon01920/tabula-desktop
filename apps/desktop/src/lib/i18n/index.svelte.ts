import { has, isLocale, languages, pickLocale, supported, texts, translate, type Locale } from "./core";

const stored = localStorage.getItem("locale");
let locale = $state<Locale>(isLocale(stored) ? stored : pickLocale(navigator.languages));

export const getLocale = () => locale;
/** For Intl: the system's own variant of the language, when it is the chosen one. */
export const region = () => (supported(navigator.language) === locale ? navigator.language : languages[locale][1]);
export function setLocale(next: Locale) {
  locale = next;
  localStorage.setItem("locale", next);
  document.documentElement.lang = next;
}
/** `lang` for an element whose text is an English stand-in. */
export const langOf = (key: string) => (texts[key]?.untranslated?.includes(locale) ? "en" : undefined);
export const t = (key: string, ...args: (string | number)[]) => translate(locale, key, ...args);
/** A kind stored in the data: translated when known, else as written (newer kinds stay readable). */
export const kindName = (prefix: string, kind: string) => (has(`${prefix}.${kind}`) ? t(`${prefix}.${kind}`) : kind);
