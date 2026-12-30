import type { AnyForm } from "../bindings/AnyForm";
import type { EditAnswer } from "../bindings/EditAnswer";
import type { FieldError } from "../bindings/FieldError";
import { planner, problemKey, refusalKey } from "./planner.svelte";

/**
 * A form as it was opened and as the student leaves it. Nothing they wrote is lost: a refusal goes beside its field, and
 * when the record changed meanwhile the form stays, shows what is stored now, and can be saved again.
 */
export class EditForm<T extends object> {
  values: T;
  /** What is stored now, after the form was overtaken. */
  theirs = $state.raw<T>();
  /** The record was deleted while the form was open. */
  isDeleted = $state(false);
  #opened: T;
  #first: T;
  #errors = $state.raw<FieldError[]>([]);
  #problem = $state.raw<string>();

  constructor(opened: T) {
    this.#opened = this.#first = opened;
    this.values = $state(structuredClone(opened));
  }
  /** The text key of what is wrong with a field. */
  error(...fields: string[]) {
    const found = this.#errors.find((item) => fields.includes(item.field));
    return found && problemKey(found.problem);
  }
  /** The text key of what stands in the way, besides the errors at the fields named here. */
  problem(...fields: string[]) {
    const other = this.#errors.find((item) => !fields.includes(item.field));
    return other ? problemKey(other.problem) : this.#problem;
  }
  /** What is stored now in a field that somebody changed since the form was opened. */
  now<K extends keyof T>(field: K): { value: T[K] } | undefined {
    if (!this.theirs || JSON.stringify(this.theirs[field]) === JSON.stringify(this.#first[field])) return;
    return { value: this.theirs[field] };
  }
  /** Whether it was saved. */
  async save(send: (opened: T, form: T) => Promise<EditAnswer>, did?: string): Promise<boolean> {
    const answer = await planner.save(() => send(this.#opened, $state.snapshot(this.values) as T), { did });
    this.#errors = answer?.status === "refused" ? answer.fields : [];
    this.isDeleted = answer?.status === "refused" && answer.reason === "deleted";
    this.#problem = !answer ? "edit.failed" : answer.status === "refused" && !answer.fields.length ? refusalKey(answer) : undefined;
    // What is stored now becomes what the next attempt starts from.
    if (answer?.status === "changed") this.#opened = this.theirs = (answer.current as AnyForm).form as unknown as T;
    return answer?.status === "saved";
  }
}
/** For a dialog without a form of the core: the text key of what stands in the way, or nothing when it was saved. */
export async function problemOf(send: () => Promise<EditAnswer>): Promise<string | undefined> {
  const answer = await planner.save(send);
  if (!answer) return "edit.failed";
  return answer.status === "refused" ? refusalKey(answer) : answer.status === "changed" ? "edit.overtaken.again" : undefined;
}
/** Text fields: an empty one means "none". */
export const orNone = (text: string) => (text.trim() ? text : null);
