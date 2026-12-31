// Storage in memory, by the rules of the note commands: for the tests of the editor.
import { toBase64, type Attachment, type News, type NoteStore, type NoteTask, type OpenedNote, type Operation, type Page, type PageAnswer, type ReadOnlyReason, type RecoveredText, type Stored, type WriteAnswer } from "../src/lib/editor/store.ts";
import type { NoteTaskAnswer } from "../src/lib/bindings/NoteTaskAnswer.ts";

type Kept = { page: Page; operations: { id: string; update: string; at: number }[]; recovered: RecoveredText[]; read?: Extract<OpenedNote, { status: "readOnly" }> };

export class MemoryStore implements NoteStore {
  #notes = new Map<string, Kept>();
  #sessions = new Map<string, { page: string; stored: number }>();
  #hearing = new Map<string, Set<(news: News) => void>>();
  #files = new Map<string, Attachment>();

  add(page: Pick<Page, "id" | "title"> & Partial<Page>, update?: Uint8Array, read?: { reason: ReadOnlyReason; content: Stored[] }) {
    const rest = { icon: null, subjectId: null, paper: null, isStarred: false, spellLanguage: null };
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

  // From here on: what the tests make happen.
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
