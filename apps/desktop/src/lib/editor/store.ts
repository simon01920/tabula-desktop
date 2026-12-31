// What the editor needs from storage, and nothing else. Names and shapes are those of the note commands (branch `feature/notes-store`,
// `commands/notes.rs`), so that they can take the place of the memory below as they are.

/** The part of `PageView` that a note shows, and its links (DATA_MODEL §3.2), for which there is no command yet. */
export type Page = {
  id: string;
  title: string;
  icon: string | null;
  subjectId: string | null;
  /** `plain`, `cream`, `tint`, `dark`; null and anything else = plain. */
  paper: string | null;
  isStarred: boolean;
  /** The language of the text. */
  spellLanguage: string | null;
  /** `lessonId`: the lesson, not the occurrence. */
  lesson: { lessonId: string; date: string } | null;
  examId: string | null;
};

/** What a note contains when no editor may be opened on it: the blocks, as `Note::content` in `tabula-notes` gives them. */
export type Stored = { type: string; attrs: Record<string, unknown>; content: Stored[] } | { text: string | null; marks: Record<string, unknown> };

export type ReadOnlyReason = "newer" | "damaged" | "unchecked" | "incomplete" | "deleted";
export type OpenedNote =
  /** Updates of Yjs (v1) in base64, to be applied in this order. `session`: ends with `closeNote`. */
  | { status: "editor"; session: string; updates: string[]; recovered: number }
  | { status: "readOnly"; reason: ReadOnlyReason; note: { content: unknown; text: string } | null; recovered: number }
  | { status: "closed" }
  | { status: "notFound" };
/** One batch of the editor. `id`: a random UUID, the same one when it is sent again. */
export type Operation = {
  id: string;
  /** Base64. */
  update: string;
  /** False: nothing the student wrote, only an empty line for the caret; must not change `lastEditedAt`. The command does not read it yet. */
  isEdit: boolean;
};
export type WriteRefusal = "sessionEnded" | "gap" | "malformed" | "tooLarge" | "idReused" | "pageMissing" | "pageDeleted" | "readOnly";
export type WriteAnswer = { status: "stored"; stored: number } | { status: "refused"; reason: WriteRefusal };
export type PageAnswer = { status: "saved" } | { status: "refused"; reason: string };
/** What a merge swallowed or damage took (ADR-0003, "Lost-text recovery"): offered until it is inserted or dismissed. */
export type RecoveredText = {
  number: number;
  /** The node name of the block it was in. */
  block: string;
  /** Empty for a block without text: then the attributes say what it was. */
  text: string;
  context: string;
  attributes: Record<string, unknown>;
  isIncomplete: boolean;
};
export type Attachment = {
  name: string;
  /** A `blob:` or `asset:` address of an image. Without it the file is not on this computer. */
  url?: string;
};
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
  /** Must not write. */
  openNote(id: string): Promise<OpenedNote>;
  /** `first`: how many operations of this session came before these. At most 32, and 16 MiB, at a time; one call at a time. */
  writeNote(session: string, first: number, operations: Operation[]): Promise<WriteAnswer>;
  closeNote(session: string): Promise<unknown>;
  renamePage(id: string, title: string): Promise<PageAnswer>;
  starPage(id: string, isStarred: boolean): Promise<PageAnswer>;
  /** Sets both: what is left out goes. */
  decoratePage(id: string, icon?: string, paper?: string): Promise<PageAnswer>;
  noteHistory(id: string): Promise<{ points: { number: number; from: number; until: number; edits: number; isThisDevice: boolean }[] }>;
  recoveredTexts(id: string): Promise<{ texts: RecoveredText[] }>;
  settleRecoveredText(id: string, number: number, isInserted: boolean): Promise<unknown>;
  /** Only once notes sync. Returns the function that stops it. */
  subscribe?(id: string, hear: (news: News) => void): () => void;
  /** Null: no such record here (yet). No command exists yet. */
  attachment(id: string): Promise<Attachment | null>;
  /** Keeps a file and gives its attachment ID. Absent while files cannot be kept: Image and File are then offered as disabled. */
  attach?(pageId: string, file: File): Promise<string>;
}

export function toBase64(bytes: Uint8Array): string {
  let text = "";
  for (let at = 0; at < bytes.length; at += 32_768) text += String.fromCharCode(...bytes.subarray(at, at + 32_768));
  return btoa(text);
}
export const fromBase64 = (text: string) => Uint8Array.from(atob(text), (letter) => letter.charCodeAt(0));

type Kept = { page: Page; operations: { id: string; update: string; at: number }[]; recovered: RecoveredText[]; read?: Extract<OpenedNote, { status: "readOnly" }> };

/** Keeps notes until the window is closed, by the rules of the commands. For tests, and for trying the editor before they are connected. */
export class MemoryStore implements NoteStore {
  #notes = new Map<string, Kept>();
  #sessions = new Map<string, { page: string; stored: number }>();
  #hearing = new Map<string, Set<(news: News) => void>>();
  #files = new Map<string, Attachment>();

  add(page: Pick<Page, "id" | "title"> & Partial<Page>, update?: Uint8Array, read?: Pick<Extract<OpenedNote, { status: "readOnly" }>, "reason"> & { content: Stored[] }) {
    const rest = { icon: null, subjectId: null, paper: null, isStarred: false, spellLanguage: null, lesson: null, examId: null };
    this.#notes.set(page.id, {
      page: { ...rest, ...page },
      operations: update ? [{ id: "", update: toBase64(update), at: 0 }] : [],
      recovered: [],
      read: read && { status: "readOnly", reason: read.reason, note: { content: read.content, text: "" }, recovered: 0 },
    });
  }
  async page(id: string) {
    const page = this.#notes.get(id)?.page;
    return page && { ...page };
  }
  async openNote(id: string): Promise<OpenedNote> {
    const note = this.#notes.get(id);
    if (!note) return { status: "notFound" };
    if (note.read) return { ...note.read, recovered: note.recovered.length };
    const session = crypto.randomUUID();
    this.#sessions.set(session, { page: id, stored: 0 });
    return { status: "editor", session, updates: note.operations.map(({ update }) => update), recovered: note.recovered.length };
  }
  async writeNote(session: string, first: number, operations: Operation[]): Promise<WriteAnswer> {
    const open = this.#sessions.get(session);
    const note = open && this.#notes.get(open.page);
    if (!open || !note) return { status: "refused", reason: "sessionEnded" };
    if (first > open.stored) return { status: "refused", reason: "gap" };
    if (operations.length > 32) return { status: "refused", reason: "tooLarge" };
    for (const { id, update } of operations.slice(open.stored - first)) {
      note.operations.push({ id, update, at: Date.now() });
      open.stored++;
    }
    return { status: "stored", stored: open.stored };
  }
  async closeNote(session: string) {
    this.#sessions.delete(session);
  }
  async #change(id: string, change: Partial<Page>): Promise<PageAnswer> {
    const note = this.#notes.get(id);
    if (!note) return { status: "refused", reason: "notFound" };
    Object.assign(note.page, change);
    return { status: "saved" };
  }
  renamePage = (id: string, title: string) => this.#change(id, { title });
  starPage = (id: string, isStarred: boolean) => this.#change(id, { isStarred });
  decoratePage = (id: string, icon?: string, paper?: string) => this.#change(id, { icon: icon ?? null, paper: paper ?? null });
  async noteHistory(id: string) {
    const all = this.#notes.get(id)?.operations.filter((item) => item.id) ?? [];
    return { points: all.map(({ at }, index) => ({ number: index + 1, from: at, until: at, edits: 1, isThisDevice: true })).reverse() };
  }
  async recoveredTexts(id: string) {
    return { texts: [...(this.#notes.get(id)?.recovered ?? [])] };
  }
  async settleRecoveredText(id: string, number: number) {
    const note = this.#notes.get(id);
    if (note) note.recovered = note.recovered.filter((item) => item.number !== number);
  }
  subscribe(id: string, hear: (news: News) => void) {
    const all = this.#hearing.get(id) ?? new Set();
    this.#hearing.set(id, all.add(hear));
    return () => void all.delete(hear);
  }
  async attachment(id: string) {
    return this.#files.get(id) ?? null;
  }

  // From here on: what the tests and the trial make happen.
  addFile(id: string, file: Attachment) {
    this.#files.set(id, file);
  }
  endSessions() {
    this.#sessions.clear();
  }
  receive(id: string, news: Partial<News>, more: { recovered?: RecoveredText[]; read?: Kept["read"] } = {}) {
    const note = this.#notes.get(id)!;
    note.operations.push(...(news.updates ?? []).map((update) => ({ id: crypto.randomUUID(), update, at: Date.now() })));
    note.recovered = more.recovered ?? note.recovered;
    note.read = more.read ?? note.read;
    for (const hear of this.#hearing.get(id) ?? []) hear({ updates: [], ...news, isRecovered: !!more.recovered });
  }
}
