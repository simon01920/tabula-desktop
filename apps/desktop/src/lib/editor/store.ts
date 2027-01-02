// What the editor needs from storage, and nothing else. In the app: the note commands (`appStore`). In the tests: tests/memory.ts.
import type { NoteHistory } from "../bindings/NoteHistory";
import type { NoteOperationInput } from "../bindings/NoteOperationInput";
import type { NoteTaskAnswer } from "../bindings/NoteTaskAnswer";
import type { OpenedNote } from "../bindings/OpenedNote";
import type { PageRefusal } from "../bindings/PageRefusal";
import type { PageView } from "../bindings/PageView";
import type { RecoveredText } from "../bindings/RecoveredText";
import type { TaskInput } from "../bindings/TaskInput";
import type { WriteAnswer } from "../bindings/WriteAnswer";
import type * as Commands from "../commands";

export type { ReadOnlyReason } from "../bindings/ReadOnlyReason";
export type { WriteRefusal } from "../bindings/WriteRefusal";
export type { OpenedNote, RecoveredText, WriteAnswer };
/** One batch of the editor. The same `id` when it is sent again. `isEdit` is false only for an empty line for the caret. */
export type Operation = NoteOperationInput;

/** `paper`: null and anything unknown = plain. The links (DATA_MODEL §3.2) have no command yet, so nothing gives them. */
export type Page = Pick<PageView, "id" | "title" | "icon" | "subjectId" | "paper" | "isStarred" | "spellLanguage" | "spellLanguage2"> & {
  /** `lessonId`: the lesson, not the occurrence. */
  lesson?: { lessonId: string; date: string };
  examId?: string;
};
/** What a note contains when no editor may be opened on it: the blocks, as `Note::content` in `tabula-notes` gives them. */
export type Stored = { type: string; attrs: Record<string, unknown>; content: Stored[] } | { text: string | null; marks: Record<string, unknown> };
export type PageAnswer = { status: "saved" } | { status: "refused"; reason: PageRefusal };
/** A task that is written in a note: `taskId` and `blockId` are the editor's own. */
export type NoteTask = { taskId: string; pageId: string; blockId: string; form: TaskInput };
/** The commands of files in pages (commands.ts); a block may name a file only after `added`. */
export type FileStore = Pick<typeof Commands, "pageFiles" | "copyFiles" | "pickFiles" | "beginUpload" | "uploadPiece" | "uploadProgress" | "finishUpload" | "cancelUpload" | "openFile" | "showFile" | "saveFile" | "keepNewVersion" | "discardNewVersion">;
/** Something came in from outside while the note is open. */
export type News = {
  /** Operations of other devices that are ready, as in `OpenedNote`. */
  updates: string[];
  /** There may be other recovered texts than before. */
  isRecovered?: boolean;
  /** The note cannot be edited here any more: the editor stores what it has, closes, and the note is opened again. */
  isReadOnly?: boolean;
};

export interface NoteStore {
  /** Undefined: there is no such page. */
  page(id: string): Promise<Page | undefined>;
  openNote(id: string): Promise<OpenedNote>;
  /** `first`: how many operations of this session came before these. At most 32, and 16 MiB, at a time; one call at a time. */
  writeNote(session: string, first: number, operations: Operation[]): Promise<WriteAnswer>;
  /** The task and its block, both or neither. Counts like one operation of `writeNote`. */
  createNoteTask(session: string, first: number, operation: Operation, task: NoteTask): Promise<NoteTaskAnswer>;
  closeNote(session: string): Promise<unknown>;
  renamePage(id: string, title: string): Promise<PageAnswer>;
  starPage(id: string, isStarred: boolean): Promise<PageAnswer>;
  /** Sets both: what is left out goes. */
  decoratePage(id: string, icon?: string, paper?: string): Promise<PageAnswer>;
  /** Both at once: without `second` it goes. Undefined: it failed, and the student has been told. */
  setPageLanguages(id: string, first: string, second?: string): Promise<PageAnswer | undefined>;
  noteHistory(id: string): Promise<NoteHistory>;
  recoveredTexts(id: string): Promise<{ texts: RecoveredText[] }>;
  settleRecoveredText(id: string, number: number, isInserted: boolean): Promise<unknown>;
  /** Only once notes sync. Returns the function that stops it. */
  subscribe?(id: string, hear: (news: News) => void): () => void;
  /** Absent while files cannot be kept: Image and File are then offered as disabled. */
  files?: FileStore;
}

export function toBase64(bytes: Uint8Array): string {
  let text = "";
  for (let at = 0; at < bytes.length; at += 32_768) text += String.fromCharCode(...bytes.subarray(at, at + 32_768));
  return btoa(text);
}
export const fromBase64 = (text: string) => Uint8Array.from(atob(text), (letter) => letter.charCodeAt(0));
