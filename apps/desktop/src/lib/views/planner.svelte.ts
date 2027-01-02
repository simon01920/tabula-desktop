// Every edit of the interface goes through here: afterwards all views ask again, and the toast offers to take it back.
import { SvelteMap } from "svelte/reactivity";
import type { CommandError } from "../bindings/CommandError";
import type { EditAnswer } from "../bindings/EditAnswer";
import type { FieldProblem } from "../bindings/FieldProblem";
import type { PageAnswer } from "../bindings/PageAnswer";
import type { Refusal } from "../bindings/Refusal";
import type { TaskView } from "../bindings/TaskView";
import type { UndoAnswer } from "../bindings/UndoAnswer";
import type { UndoHistory } from "../bindings/UndoHistory";
import { absenceSettingsForm, canUndoRedo, redo, toggleTaskDone, undo, updateAbsenceSettings } from "../commands";
import { settleNotes } from "../editor/leaving.ts";
import { errorKey, has } from "../i18n/core";
import { langOf, t } from "../i18n/index.svelte";

/** `undo`: how many edits its button takes back. */
type Toast = { text: string; lang?: string; isProblem?: boolean; isLong?: boolean; stays?: boolean; undo?: number; redo?: boolean };
/** `at`: its place in the list where it was ticked. */
type Tick = { task: TaskView; isDone: boolean; at: number; isUndone?: boolean };

/** What to write beside a field. */
export const problemKey = (problem: FieldProblem) => (problem === "creditsInvalid" ? "editor.subject.issue.badCredits" : has(`edit.problem.${problem}`) ? `edit.problem.${problem}` : "edit.problem.invalid");
export const refusalKey = ({ fields, reason }: Refusal) => (fields.length ? problemKey(fields[0].problem) : `edit.refused.${reason}`);

class Planner {
  /** Raised by every write, also one that failed: part of it may be done. `load` then asks again, and nothing kept counts. */
  version = $state(0);
  toast = $state.raw<Toast>();
  /** Tasks ticked while the toast is shown: they stay where they are until it goes. */
  ticks = new SvelteMap<string, Tick>();
  #history: UndoHistory = { undo: null, redo: null };
  /** What the edits of this session did, in words more exact than the core's codes: those done, and those taken back. */
  // `label`: the core's own. `key` counts only while it is the one that is taken back: notes and purges change the core's list too.
  #done: { label: string | null; key: string }[] = [];
  #undone: { label: string | null; key: string }[] = [];

  constructor() {
    canUndoRedo().then((history) => (this.#history = history), () => {});
  }

  #say(key: string, more: Partial<Toast> = {}, ...args: string[]) {
    this.toast = { text: t(key, ...args), lang: langOf(key), ...more };
  }
  fail = (error: CommandError): void => this.#say(errorKey(error.code), { isProblem: true });

  #name = (label: string | null) => (label && has(`edit.done.${label}`) ? `edit.done.${label}` : "edit.done");

  /**
   * For a form: a refusal and an overtaken form come back to it. Without an answer the failure is in the toast.
   * `did`: the key of what happened, where the code of the edit is too general. `quiet`: Undo knows it, no toast says it.
   */
  async save(send: () => Promise<EditAnswer>, { edits = 1, did, quiet = false }: { edits?: number; did?: string; quiet?: boolean } = {}): Promise<EditAnswer | undefined> {
    try {
      const answer = await send();
      if (answer.status === "saved" && answer.changed.length) {
        const key = did ?? this.#name(answer.history.undo);
        this.#history = answer.history;
        this.#done.push({ label: answer.history.undo, key });
        this.#undone = [];
        if (!quiet) this.#say(key, { undo: edits });
      }
      return answer;
    } catch (error) {
      this.fail(error as CommandError);
    } finally {
      this.version++;
    }
  }
  /** An edit of pages: it answers as one of the planner does, but names its refusals in its own way. */
  async page(send: () => Promise<PageAnswer>, quiet = false): Promise<PageAnswer | undefined> {
    const answer = (await this.save(send as unknown as () => Promise<EditAnswer>, { quiet })) as unknown as PageAnswer | undefined;
    if (answer?.status === "refused") this.#say(has(`pages.refused.${answer.reason}`) ? `pages.refused.${answer.reason}` : "pages.refused", { isProblem: true });
    return answer;
  }
  /** After a delete for good, which takes entries out of the core's list. */
  purged(history: UndoHistory) {
    this.#history = history;
  }
  /** For a button without a form: whatever stands in the way is said in the toast. */
  async act(send: () => Promise<EditAnswer>, more: { edits?: number; did?: string } = {}): Promise<boolean> {
    const answer = await this.save(send, more);
    if (answer?.status === "refused") this.#say(refusalKey(answer), { isProblem: true });
    if (answer?.status === "changed") this.#say("edit.overtaken.again", { isProblem: true });
    return answer?.status === "saved";
  }

  isDone = (task: TaskView) => this.ticks.get(task.id)?.isDone ?? task.completedAt !== null;
  /** Shown at once, taken back when it is refused. */
  async toggle(task: TaskView, at = 0) {
    const before = this.ticks.get(task.id);
    const isDone = !this.isDone(task);
    this.ticks.delete(task.id); // the last one ticked is the last in the map
    this.ticks.set(task.id, { task: before?.task ?? task, isDone, at: before?.at ?? at });
    if (await this.act(() => toggleTaskDone(task.id, isDone))) return;
    if (before) this.ticks.set(task.id, before);
    else this.ticks.delete(task.id);
  }
  /** `tasks` with those that were ticked away from it, `belongs` says which. */
  keep(tasks: TaskView[], belongs: (task: TaskView) => boolean): TaskView[] {
    const all = [...tasks];
    for (const { task, at } of this.ticks.values()) {
      if (belongs(task) && !all.some((item) => item.id === task.id)) all.splice(at, 0, task);
    }
    return all;
  }

  /** The row stays, with its tick turned round: undo takes the last one, redo the one undone last. */
  #turn(isRedo: boolean) {
    const all = [...this.ticks].filter(([, tick]) => !!tick.isUndone === isRedo);
    const [id, tick] = (isRedo ? all[0] : all.at(-1)) ?? [];
    if (id && tick) this.ticks.set(id, { ...tick, isDone: !tick.isDone, isUndone: !isRedo });
  }
  async #back(command: () => Promise<UndoAnswer>, steps: number, isRedo: boolean) {
    try {
      let answer!: UndoAnswer;
      let key: string | undefined;
      // What an open note has not stored yet goes first: nothing typed is lost with what is taken back.
      await settleNotes();
      for (let step = 0; step < steps; step++) {
        answer = await command();
        key = undefined;
        if (answer.label) {
          const [from, to] = isRedo ? [this.#undone, this.#done] : [this.#done, this.#undone];
          key = from.at(-1)?.label === answer.label ? from.pop()!.key : this.#name(answer.label);
          to.push({ label: answer.label, key });
        }
        if (answer.label === "task.complete" || answer.label === "task.reopen") this.#turn(isRedo);
      }
      this.#history = answer.history;
      const what = t(key ?? "edit.done");
      const other = isRedo ? { undo: 1 } : { redo: true };
      if (answer.outcome === "partly") this.#say("edit.undo.partly", { isProblem: true }, String(answer.skipped.length));
      else if (answer.outcome === "refused" && answer.refusal) this.#say(refusalKey(answer.refusal), { isProblem: true });
      else if (answer.outcome === "nothing") this.#say(isRedo ? "edit.redo.nothing" : "edit.undo.nothing");
      else if (answer.outcome === "nothingLeft") this.#say("edit.undo.nothingLeft", { isProblem: true });
      else if (answer.warnings.length) this.#say("edit.undo.warning", { isProblem: true, ...other });
      else this.#say(isRedo ? "edit.redo.done" : "edit.undo.done", other, what);
    } catch (error) {
      this.fail(error as CommandError);
    } finally {
      this.version++;
    }
  }
  undo = (steps = 1) => (this.#history.undo ? this.#back(undo, steps, false) : this.#say("edit.undo.nothing"));
  redo = () => (this.#history.redo ? this.#back(redo, 1, true) : this.#say("edit.redo.nothing"));

  /** The toast goes, and with it the tasks that were ticked. */
  settle() {
    this.toast = undefined;
    this.ticks.clear();
  }
}
export const planner = new Planner();

/** Off keeps the records. */
export async function trackAbsences(isEnabled: boolean) {
  const form = await absenceSettingsForm().catch(planner.fail);
  if (form) await planner.act(() => updateAbsenceSettings(form, { ...form, isEnabled }));
}
