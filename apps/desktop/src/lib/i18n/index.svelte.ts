import { has, translate, type Locale } from "./core";

const stored = localStorage.getItem("locale");
let locale = $state<Locale>(stored === "sk" || stored === "en" ? stored : navigator.language.startsWith("sk") ? "sk" : "en");

export const getLocale = () => locale;
/** For Intl: the system's own variant of the language, when it is the chosen one. */
export const region = () =>
  navigator.language.startsWith(locale) ? navigator.language : locale === "sk" ? "sk-SK" : "en-GB";
export function setLocale(next: Locale) {
  locale = next;
  localStorage.setItem("locale", next);
  document.documentElement.lang = next;
}
export const t = (key: string, ...args: (string | number)[]) => translate(locale, key, ...args);
/** A kind stored in the data: translated when known, else as written (newer kinds stay readable). */
export const kindName = (prefix: string, kind: string) => (has(`${prefix}.${kind}`) ? t(`${prefix}.${kind}`) : kind);
