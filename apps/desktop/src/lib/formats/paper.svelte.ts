// The sheet that a note is printed on (docs/specs/EDITOR.md §6): chosen once, remembered on this computer.
/** In millimetres. */
export const SIZES = { a4: [210, 297], letter: [215.9, 279.4] } as const;
export const MARGINS = { normal: 20, narrow: 12.7, wide: 30 } as const;
export type Sheet = { size: keyof typeof SIZES; margin: keyof typeof MARGINS };

/** Where paper is sold as Letter; everywhere else it is A4. */
const LETTER = "US CA MX GT SV HN NI CR PA CO VE CL PH PR DO".split(" ");
export const usualSize = (language: string): Sheet["size"] => (LETTER.includes(new Intl.Locale(language).maximize().region ?? "") ? "letter" : "a4");

const stored = <T extends string>(key: string, among: Record<T, unknown>, usual: T) => {
  const value = localStorage.getItem(key);
  return value && Object.hasOwn(among, value) ? (value as T) : usual;
};
/** `isAsked`: its form is open. */
export const paper = $state<Sheet & { isAsked: boolean }>({ size: stored("paper.size", SIZES, usualSize(navigator.language)), margin: stored("paper.margin", MARGINS, "normal"), isAsked: false });

export function keepPaper({ size, margin }: Sheet) {
  Object.assign(paper, { size, margin });
  localStorage.setItem("paper.size", size);
  localStorage.setItem("paper.margin", margin);
}
