// Storage in memory, by the rules of the note commands: for the tests of the editor.
import { toBase64, type FileStore, type News, type NoteStore, type NoteTask, type OpenedNote, type Operation, type Page, type PageAnswer, type ReadOnlyReason, type RecoveredText, type Stored, type WriteAnswer } from "../src/lib/editor/store.ts";
import type { NoteTaskAnswer } from "../src/lib/bindings/NoteTaskAnswer.ts";
import type { FileView } from "../src/lib/bindings/FileView.ts";

type Kept = { page: Page; operations: { id: string; update: string; at: number }[]; recovered: RecoveredText[]; read?: Extract<OpenedNote, { status: "readOnly" }> };

export class MemoryStore implements NoteStore {
  #notes = new Map<string, Kept>();
  #sessions = new Map<string, { page: string; stored: number }>();
  #hearing = new Map<string, Set<(news: News) => void>>();

  add(page: Pick<Page, "id" | "title"> & Partial<Page>, update?: Uint8Array, read?: { reason: ReadOnlyReason; content: Stored[] }) {
    const rest = { icon: null, subjectId: null, paper: null, isStarred: false, spellLanguage: null, spellLanguage2: null };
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
      const same = note.operations.find((item) => item.id === id);
      if (same && same.update !== update) return { status: "refused", reason: "idReused" };
      if (!same) note.operations.push({ id, update, at: Date.now() });
      open.stored++;
    }
    return { status: "stored", stored: open.stored };
  }
  /** The tasks that were made with their blocks. */
  tasks = new Map<string, NoteTask>();
  async createNoteTask(session: string, first: number, operation: Operation, task: NoteTask): Promise<NoteTaskAnswer> {
    const written = await this.writeNote(session, first, [operation]);
    if (written.status === "refused") return written;
    this.tasks.set(task.taskId, task);
    return { ...written, task: { id: task.taskId, changed: [], warnings: [], history: { undo: "task.create", redo: null } } };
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
  setPageLanguages = (id: string, first: string, second?: string) => this.#change(id, { spellLanguage: first, spellLanguage2: second ?? null });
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

  // From here on: what the tests make happen.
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

/** The file commands in memory: records by page, uploads in pieces, and what was asked. */
export class FakeFiles implements FileStore {
  records = new Map<string, { page: string; view: FileView }>();
  uploads = new Map<string, { page: string; name: string; bytes: number }>();
  asked: string[] = [];
  /** What the next dialog gives. */
  picked: string[] = [];
  /** Of every picture that is added. */
  pixels: [number, number] = [1200, 1600];

  add(page: string, name: string, bytes = 1, id: string = crypto.randomUUID()): FileView {
    const picture = /\.(png|jpg)$/.test(name);
    const view: FileView = { id, fileName: name, byteCount: bytes, mimeType: picture ? "image/png" : "application/pdf", show: picture ? "picture" : "card", pixelWidth: picture ? this.pixels[0] : null, pixelHeight: picture ? this.pixels[1] : null, isMissing: false, hasNewVersion: false };
    this.records.set(id, { page, view });
    return view;
  }
  /** As in Rust: the page's own record of it, else the record with this ID, whoever has it. */
  #own = (page: string, id: string) => this.records.get(this.copies.get(page + id) ?? id);
  copies = new Map<string, string>();
  async pageFiles(page: string, ids: string[]) {
    return ids.map((id) => this.#own(page, id)?.view ?? null);
  }
  async copyFiles(page: string, ids: string[]) {
    const files = ids.map((id) => {
      const found = this.#own(page, id);
      if (!found || found.page === page) return found?.view ?? null;
      this.asked.push("copy");
      const view = this.add(page, found.view.fileName);
      this.copies.set(page + id, view.id);
      return view;
    });
    return { status: "copied" as const, files };
  }
  async pickFiles(page: string) {
    return { status: "picked" as const, files: this.picked.map((name) => {
      const upload = crypto.randomUUID();
      this.uploads.set(upload, { page, name, bytes: 5 });
      return { upload, fileName: name, byteCount: 5 };
    }) };
  }
  async beginUpload(page: string, name: string) {
    const upload = crypto.randomUUID();
    this.uploads.set(upload, { page, name, bytes: 0 });
    this.asked.push(`begin ${name}`);
    return { status: "begun" as const, upload };
  }
  async uploadPiece(upload: string, at: number, piece: string) {
    const found = this.uploads.get(upload);
    if (!found) return { status: "refused" as const, reason: "uploadEnded" as const };
    if (at !== found.bytes) return { status: "refused" as const, reason: "wrongPlace" as const };
    found.bytes += atob(piece).length;
    this.asked.push("piece");
    return { status: "copied" as const, bytes: found.bytes };
  }
  async uploadProgress(upload: string) {
    return { status: "copied" as const, bytes: this.uploads.get(upload)?.bytes ?? 0 };
  }
  async finishUpload(upload: string) {
    const found = this.uploads.get(upload);
    if (!found) return { status: "refused" as const, reason: "uploadEnded" as const };
    this.uploads.delete(upload);
    if (!found.bytes) return { status: "refused" as const, reason: "empty" as const };
    return { status: "added" as const, file: this.add(found.page, found.name, found.bytes) };
  }
  async cancelUpload(upload: string) {
    this.asked.push("cancel");
    this.uploads.delete(upload);
    return null;
  }
  async openFile() {
    return { status: "opened" as const };
  }
  async showFile() {
    return { status: "done" as const };
  }
  async saveFile() {
    return { status: "done" as const };
  }
  async keepNewVersion() {
    return { status: "refused" as const, reason: "nothingNew" as const };
  }
  async discardNewVersion() {
    return { status: "discarded" as const, beside: [] };
  }
}
