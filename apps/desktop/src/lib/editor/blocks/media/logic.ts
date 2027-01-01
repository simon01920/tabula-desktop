// What a picture or a file in a note shows and how wide it is (EDITOR §2.5, DESIGN_SYSTEM §8.26). No window needed.
import type { FileView } from "../../../bindings/FileView";
import type { IconName } from "../../../ui/icons";
import type { FileStore } from "../../store.ts";

/** A picture that would stand higher gets the width that makes it this high. */
export const HIGHEST = 640;
/** More than this is refused before a byte is copied; Rust refuses it too. */
export const LARGEST = 2 * 1024 ** 3;
export const SNAPS = [25, 50, 75, 100];
/** A picture of more is not shown in the page; Rust says the same. */
export const MOST_PIXELS = 100_000_000;
const clamp = (percent: number) => Math.min(100, Math.max(10, Math.round(percent)));

/** How many pixels a PNG, JPEG, GIF, BMP, WebP or AVIF has, by its head. Undefined: not found there. */
export function pixelsOf(head: Uint8Array): number | undefined {
  const view = new DataView(head.buffer, head.byteOffset, head.byteLength);
  const text = (at: number, length: number) => String.fromCharCode(...head.subarray(at, at + length));
  const u24 = (at: number) => view.getUint16(at, true) + (head[at + 2] << 16);
  try {
    if (text(1, 3) === "PNG") return view.getUint32(16) * view.getUint32(20);
    if (text(0, 4) === "GIF8") return view.getUint16(6, true) * view.getUint16(8, true);
    if (text(0, 2) === "BM") return Math.abs(view.getInt32(18, true) * view.getInt32(22, true));
    if (text(8, 4) === "WEBP") {
      if (text(12, 4) === "VP8X") return (u24(24) + 1) * (u24(27) + 1);
      if (text(12, 4) === "VP8 ") return (view.getUint16(26, true) & 0x3fff) * (view.getUint16(28, true) & 0x3fff);
      const bits = view.getUint32(21, true);
      return ((bits & 0x3fff) + 1) * (((bits >>> 14) & 0x3fff) + 1);
    }
    if (view.getUint16(0) === 0xffd8) {
      for (let at = 2; head[at] === 0xff; ) {
        const mark = head[at + 1];
        if (mark === 0xff) at++;
        else if (mark >= 0xc0 && mark <= 0xcf && mark !== 0xc4 && mark !== 0xc8 && mark !== 0xcc) return view.getUint16(at + 5) * view.getUint16(at + 7);
        else at += 2 + view.getUint16(at + 2);
      }
    }
    if (text(4, 4) === "ftyp") {
      // The largest of its "ispe" boxes: a small preview has one too.
      let most: number | undefined;
      for (let at = 4; at + 16 <= head.length; at++) if (head[at] === 0x69 && text(at, 4) === "ispe") most = Math.max(most ?? 0, view.getUint32(at + 8) * view.getUint32(at + 12));
      return most;
    }
  } catch {
    // Cut off in the middle of a number.
  }
}

/** The `width` a picture gets when it is put in; null: its natural size, at most the column. */
export function fitWidth(width: number | null | undefined, height: number | null | undefined, column: number): number | null {
  if (!width || !height || !column) return null;
  return (Math.min(width, column) * height) / width > HIGHEST + 0.5 ? clamp(Math.floor((HIGHEST * width * 100) / height / column)) : null;
}
/** While dragging: whole percent, caught within 1.5 % of a quarter. */
export const snap = (percent: number) => SNAPS.find((mark) => Math.abs(percent - mark) <= 1.5) ?? clamp(percent);
/** What a stored `width` means: anything else is ignored. */
export const percentOf = (value: unknown) => (typeof value === "number" && Number.isFinite(value) ? clamp(value) : null);

export function sizeText(bytes: number, locale: string): string {
  let [value, at] = [bytes, 0];
  while (value >= 1000 && at < 3) [value, at] = [value / 1024, at + 1];
  return `${value.toLocaleString(locale, { maximumFractionDigits: at && value < 10 ? 1 : 0 })} ${["B", "KB", "MB", "GB"][at]}`;
}
/** "4 of 500 MB": the unit once, when it is the same. */
export function ofText(done: number, all: number, locale: string): [string, string] {
  const [a, b] = [sizeText(done, locale), sizeText(all, locale)];
  const unit = b.slice(b.lastIndexOf(" "));
  return [a.endsWith(unit) ? a.slice(0, -unit.length) : a, b];
}
/** "0:42", "1:02:03". */
export function timeText(seconds: number): string {
  const all = Number.isFinite(seconds) ? Math.max(0, Math.floor(seconds)) : 0;
  const [hours, minutes, rest] = [Math.floor(all / 3600), Math.floor(all / 60) % 60, String(all % 60).padStart(2, "0")];
  return hours ? `${hours}:${String(minutes).padStart(2, "0")}:${rest}` : `${minutes}:${rest}`;
}
/** In capitals, for the file sheet. Longer than four characters: none. */
export function endingOf(name: string): string {
  const ending = /\.([^.\s]{1,4})$/.exec(name)?.[1] ?? "";
  return ending.toUpperCase();
}
type Kind = "picture" | "sound" | "video" | "archive" | "document" | "slides" | "sheet" | "program" | "text" | "file";
const byEnding: Partial<Record<string, Kind>> = {};
for (const [kind, endings] of Object.entries({
  picture: "png jpg jpeg webp gif avif bmp svg heic heif tif tiff", sound: "mp3 m4a wav flac ogg aac wma", video: "mp4 mov webm mkv avi wmv", archive: "zip rar 7z gz tar", document: "pdf doc docx odt rtf pages", slides: "ppt pptx odp key", sheet: "xls xlsx xlsm ods csv tsv numbers", program: "exe msi bat cmd ps1 sh app dmg jar lnk scr com vbs js", text: "txt md",
})) for (const ending of endings.split(" ")) byEnding[ending] = kind as Kind;
export function kindOfFile(name: string): Kind {
  return byEnding[/\.([^.]+)$/.exec(name)?.[1].toLowerCase() ?? ""] ?? "file";
}
export const iconOf: Record<Kind, IconName> = { picture: "image", sound: "music", video: "film", archive: "archive", document: "textFile", slides: "slides", sheet: "timetable", program: "program", text: "textFile", file: "page" };

/**
 * The records the blocks of a note mean, as its page has them. A block that names a file of another page (pasted, dragged or brought
 * back from there) gets the page's own record, or that page could take the file with it (DATA_MODEL §3.7c). `pageFiles` cannot tell
 * the two apart, so every editable note asks `copyFiles`, which writes nothing for a record the page has. Null: nobody has it.
 */
export async function claim(files: Pick<FileStore, "pageFiles" | "copyFiles">, page: string, ids: string[], isEditable: boolean): Promise<(FileView | null)[]> {
  if (isEditable) {
    const copied = await files.copyFiles(page, ids);
    if (copied.status === "copied") return copied.files;
  }
  return files.pageFiles(page, ids);
}

/** A paste with picture bytes uses the bytes, also beside HTML of a single picture; text that brings a picture of itself stays text. */
export function takesFiles(files: number, html: string): boolean {
  if (!files || html.includes("data-tabula=")) return false;
  return !html.replace(/<(style|title|script)[\s\S]*?<\/\1>|<!--[\s\S]*?-->|<[^>]*>|&nbsp;/gi, "").trim();
}
