// Export and import between a note and storage. The window's part (toasts, the file field) is in ui.ts.
import type { Node, Schema } from "@tiptap/pm/model";
import { prosemirrorJSONToYDoc } from "@tiptap/y-tiptap";
import * as Y from "yjs";
import type { FileRefusal } from "../bindings/FileRefusal";
import type * as Commands from "../commands";
import { FIELD } from "../editor/session.ts";
import { fromBase64, toBase64 } from "../editor/store.ts";
import { MOST_BYTES } from "../editor/large.ts";
import type { Facts, Lost, Made, Picture } from "./export.ts";
import { fromMarkdown, type Refused } from "./import.ts";
import type { Parsed } from "./lex.ts";

/** What one operation of a note may hold (session.ts): an import is one, so it is all there or not at all. */
const LARGEST = 8_000_000;
export type ExportStore = Pick<typeof Commands, "tasks" | "exams" | "page" | "pageFiles" | "timetableWeek" | "pagePicture" | "exportFile">;
export type ImportStore = Pick<typeof Commands, "createPage" | "openNote" | "writeNote" | "closeNote" | "deletePage" | "purgePage">;

const ids = (doc: Node, type: string, attribute: string) => {
  const found = new Set<string>();
  doc.descendants((node) => void (node.type.name === type && node.attrs[attribute] && found.add(node.attrs[attribute])));
  return [...found];
};
/** What the records say that the note only names. A record that cannot be read leaves the block's name. */
async function factsOf(doc: Node, pageId: string, store: ExportStore, word: Facts["word"]): Promise<Facts & { bytes: (id: string) => number }> {
  const quiet = <T>(ask: Promise<T>) => ask.catch(() => undefined);
  const files = new Set<string>();
  doc.descendants((node) => {
    const id = node.attrs.attachmentId ?? node.attrs.transcriptId;
    if (id) files.add(id);
  });
  const has = (type: string, attribute: string) => ids(doc, type, attribute).length > 0;
  const [tasks, exams, week] = await Promise.all([has("homeworkBlock", "taskId") ? quiet(store.tasks()) : undefined, has("examLink", "examId") ? quiet(store.exams()) : undefined, has("lessonChip", "lessonId") ? quiet(store.timetableWeek()) : undefined]);
  const allTasks = new Map([...(tasks?.groups.flatMap((group) => group.tasks) ?? []), ...(tasks?.completed ?? [])].map((task) => [task.id, task]));
  const allExams = new Map([exams?.next, ...[...(exams?.periods ?? []), ...(exams?.weeks ?? [])].flatMap((group) => group.exams), ...(exams?.history ?? [])].flatMap((exam) => (exam ? [[exam.id, exam]] : [])));
  const lessons = week?.week?.days.flatMap((day) => day.lessons) ?? [];
  const pages = new Map<string, string>();
  for (const id of [...ids(doc, "pageChip", "pageId"), ...ids(doc, "documentBlock", "pageId")]) {
    const found = await quiet(store.page(id));
    if (found) pages.set(id, found.page.title.trim() || word("editor.untitled"));
  }
  const names = new Map<string, string>();
  const sizes = new Map<string, number>();
  const asked = [...files];
  for (let at = 0; at < asked.length; at += 100) {
    const some = asked.slice(at, at + 100);
    (await quiet(store.pageFiles(pageId, some)))?.forEach((file, index) => file && !file.isMissing && (names.set(some[index], file.fileName), sizes.set(some[index], file.byteCount)));
  }
  return {
    word,
    task: (id) => {
      const task = allTasks.get(id);
      return task && { title: task.title, done: task.completedAt !== null, due: task.dueDate ?? undefined };
    },
    exam: (id) => {
      const exam = allExams.get(id);
      return exam && `${exam.title}, ${exam.date}`;
    },
    // A lesson of this week: "<lesson>_<date>" is one occurrence of it.
    lesson: (id) => lessons.find((item) => item.id.startsWith(id))?.subject.name,
    page: (id) => pages.get(id),
    file: (id) => names.get(id),
    bytes: (id: string) => sizes.get(id) ?? 0,
  };
}

/** One way a note leaves the app (the list is in ui.ts). `pictures`: they go into the file, for Word as it can show them. "paper": onto the print page. */
export type Format = { id: string; name: string; extension: string; pictures?: "any" | "word" | "paper"; make: (doc: Node, facts: Facts) => Made | Promise<Made> };

/** What Rust takes (state/files.rs). */
export const MOST_EXPORT = 200 * 1024 * 1024;

/** How a JPEG or PNG is to be turned to stand upright, from its EXIF: 1 (as stored) to 8. */
export function orientation(url: string): number {
  const kind = /^data:image\/(jpeg|png);base64,/.exec(url);
  if (!kind) return 1;
  const at = kind[0].length;
  // The note stands at the start, before the picture itself.
  const bytes = fromBase64(url.slice(at, at + 262_144));
  const view = new DataView(bytes.buffer);
  /** Where the EXIF block begins: a marker of a JPEG, or the eXIf chunk of a PNG. */
  const exif = () => {
    if (kind[1] === "png") {
      for (let next = 8; view.getUint32(next + 4) !== 0x49444154; next += 12 + view.getUint32(next)) if (view.getUint32(next + 4) === 0x65584966) return next + 8; // "IDAT", "eXIf"
    } else {
      for (let next = 2; view.getUint8(next) === 0xff && view.getUint8(next + 1) !== 0xda; next += 2 + view.getUint16(next + 2)) {
        if (view.getUint8(next + 1) === 0xe1 && view.getUint32(next + 4) === 0x45786966) return next + 10; // "Exif"
      }
    }
  };
  try {
    const tiff = exif();
    if (tiff !== undefined) {
      const little = view.getUint16(tiff) === 0x4949;
      const list = tiff + view.getUint32(tiff + 4, little);
      for (let entry = list + 2; entry < list + 2 + 12 * view.getUint16(list, little); entry += 12) {
        const value = view.getUint16(entry + 8, little);
        if (view.getUint16(entry, little) === 0x0112) return value >= 1 && value <= 8 ? value : 1;
      }
    }
  } catch {
    // A note that is cut off or wrong says nothing.
  }
  return 1;
}

/**
 * Word shows only some kinds, wants the size, and ignores the EXIF note that turns a phone's photo: such a photo is drawn
 * upright (the browser applies the note), the other kinds as PNG.
 */
export async function forWord(url: string): Promise<Picture> {
  const image = new Image();
  image.src = url;
  await image.decode();
  const [width, height] = [image.naturalWidth || 600, image.naturalHeight || 400];
  const isTurned = orientation(url) > 1;
  if (!isTurned && /^data:image\/(png|jpeg|gif|bmp);/.test(url)) return { url, width, height };
  const canvas = Object.assign(document.createElement("canvas"), { width, height });
  canvas.getContext("2d")!.drawImage(image, 0, 0, width, height);
  return { url: canvas.toDataURL(isTurned && url.startsWith("data:image/jpeg") ? "image/jpeg" : "image/png", 0.92), width, height };
}
async function picturesOf(doc: Node, pageId: string, store: ExportStore, prepare: (url: string) => Promise<Picture>) {
  const found = new Map<string, Picture>();
  // One after another: each is in memory as a whole.
  for (const id of ids(doc, "image", "attachmentId")) {
    const picture = await store.pagePicture(pageId, id).then((url) => (url ? prepare(url) : undefined)).catch(() => undefined);
    if (picture) found.set(id, picture);
  }
  return found;
}

export type Outcome = { status: "done"; lost: Lost[] } | { status: "cancelled" } | { status: "failed"; reason?: FileRefusal };

export async function exportNote(format: Format, doc: Node, page: { id: string; title: string; language?: string }, store: ExportStore, word: Facts["word"], draw = forWord): Promise<Outcome> {
  const folder = crypto.randomUUID();
  const own = await factsOf(doc, page.id, store, word);
  if (format.pictures && format.id !== "print") {
    // Before any picture is read: each use of one is in the file, and HTML writes it in base64.
    let size = 0;
    doc.descendants((node) => void (node.type.name === "image" && (size += own.bytes(node.attrs.attachmentId))));
    if (size > (format.pictures === "any" ? MOST_EXPORT * 0.75 : MOST_EXPORT)) return { status: "failed", reason: "tooLarge" };
  }
  const prepare = format.pictures === "word" ? draw : async (url: string) => ({ url });
  const pictures = format.pictures ? await picturesOf(doc, page.id, store, prepare) : undefined;
  const facts = { ...own, folder, title: page.title, language: page.language, picture: (id: string) => pictures?.get(id) };
  const { data, isBase64 = false, files = [], lost } = await format.make(doc, facts);
  const isBinary = isBase64 || typeof data !== "string";
  if (data.length * (isBase64 ? 0.75 : 1) > MOST_EXPORT + 2) return { status: "failed", reason: "tooLarge" };
  const sent = typeof data !== "string" ? (data.toBase64?.() ?? toBase64(data)) : data;
  const answer = await store.exportFile(page.id, page.title, format.extension, sent, isBinary, folder, files.map((file) => file.id), files.map((file) => file.name));
  if (answer.status === "done") return { status: "done", lost };
  return answer.status === "cancelled" ? { status: "cancelled" } : { status: "failed", reason: answer.reason };
}

/** A new page under the subject with what the file holds, or a plain reason and nothing. */
export async function importFile(file: File, subjectId: string | null, language: string, schema: Schema, store: ImportStore, parse?: (text: string) => Promise<Parsed>): Promise<{ id: string; frontMatter?: boolean } | { refused: Refused | "failed" }> {
  if (file.size > MOST_BYTES) return { refused: "large" };
  let source: string;
  try {
    source = new TextDecoder("utf-8", { fatal: true }).decode(await file.arrayBuffer());
  } catch {
    return { refused: "binary" };
  }
  const read = await fromMarkdown(source, schema, parse);
  if ("refused" in read) return read;
  const update = read.doc.content?.length ? Y.encodeStateAsUpdate(prosemirrorJSONToYDoc(schema, read.doc, FIELD)) : undefined;
  if (update && update.length > LARGEST) return { refused: "large" };
  const title = file.name.replace(/\.(md|markdown|txt)$/i, "").slice(0, 300).toWellFormed();
  const made = await store.createPage({ title, icon: null, paper: null, subjectId, parentPageId: null, spellLanguage: language });
  if (made.status !== "saved") return { refused: "failed" };
  const done = read.frontMatter ? { id: made.id, frontMatter: true } : { id: made.id };
  if (!update) return done;
  let session: string | undefined;
  try {
    const opened = await store.openNote(made.id);
    if (opened.status !== "editor") throw new Error(opened.status);
    session = opened.session;
    const answer = await store.writeNote(session, 0, [{ id: crypto.randomUUID(), update: toBase64(update), isEdit: true }]);
    await store.closeNote(session);
    session = undefined;
    if (answer.status !== "stored") throw new Error(answer.status);
  } catch {
    // Nothing half imported.
    if (session) await store.closeNote(session).catch(() => {});
    await store.deletePage(made.id).then(() => store.purgePage(made.id, [])).catch(() => {});
    return { refused: "failed" };
  }
  return done;
}
