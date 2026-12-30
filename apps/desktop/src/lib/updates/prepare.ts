// Before an installation: nothing the student wrote may get lost (docs/specs/UPDATES.md §5.3). Without Svelte, for the tests.
import type { PreparedResult } from "../bindings/PreparedResult";
import type { UpdatePrepare } from "../bindings/UpdatePrepare";
import type { UpdateState } from "../bindings/UpdateState";

/** `isLate`: the back-end was told "unsaved" already, because it does not wait longer. */
export type Question = { token: number; reason: "restart" | "quit"; isLate: boolean };
type Ways = {
  /** The forms that hold something unsaved. */
  drafts: () => object[];
  answer: (token: number, result: PreparedResult) => void;
  restart: () => Promise<UpdateState | undefined>;
  quit: () => void;
  /** The question opens, changes, or goes. */
  ask: (question?: Question) => void;
};

/** How long a choice to give up a form waits for the request it was made for. */
const FORGET = 2_000;

export class Preparation {
  #ways: Ways;
  #question?: Question;
  /** "Don't save": these forms, for the one request that follows at once. */
  #givenUp?: Set<object>;
  #forgets?: ReturnType<typeof setTimeout>;

  constructor(ways: Ways) {
    this.#ways = ways;
  }
  get isAsking() {
    return !!this.#question;
  }
  #ask(question?: Question) {
    this.#question = question;
    this.#ways.ask(question);
  }
  #forget() {
    clearTimeout(this.#forgets);
    this.#givenUp = undefined;
  }

  /** `left`: milliseconds until the back-end stops waiting. */
  asked({ token, reason }: Pick<UpdatePrepare, "token" | "reason">, left: number) {
    const givenUp = this.#givenUp;
    this.#forget();
    if (this.#ways.drafts().every((form) => givenUp?.has(form))) return this.#ways.answer(token, "ready");
    // Nobody is at the window to answer.
    if (reason === "tray") return this.#ways.answer(token, "unsaved");
    this.#ask({ token, reason, isLate: false });
    setTimeout(() => {
      if (this.#question?.token !== token || this.#question.isLate) return;
      this.#ask({ token, reason, isLate: true });
      this.#ways.answer(token, "unsaved");
    }, Math.max(0, left - 1_000));
  }

  /** "keep": go on writing. "drop": give up what is open now. "saved": nothing is unsaved any more. */
  async choose(choice: "keep" | "drop" | "saved") {
    const question = this.#question;
    if (!question) return;
    this.#ask();
    if (!question.isLate) return this.#ways.answer(question.token, choice === "keep" ? "cancelled" : "ready");
    if (choice === "keep") return;
    if (choice === "drop") {
      this.#givenUp = new Set(this.#ways.drafts());
      this.#forgets = setTimeout(() => this.#forget(), FORGET);
    }
    // What the student wanted: an app that starts again, or one that is closed.
    if (question.reason === "quit") return this.#ways.quit();
    if ((await this.#ways.restart()) !== "preparing") this.#forget();
  }
}
