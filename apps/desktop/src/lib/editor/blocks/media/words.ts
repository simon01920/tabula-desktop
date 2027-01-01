import { getLocale, t } from "../../../i18n/index.svelte";
import { endingOf, kindOfFile, sizeText } from "./logic.ts";

/** "PDF document". */
export function kindText(name: string): string {
  const ending = endingOf(name);
  if (!ending) return t("media.kind.none");
  return t(`media.kind.${kindOfFile(name)}`, ending === "JPG" ? "JPEG" : ending);
}
export const size = (bytes: number) => sizeText(bytes, getLocale());
