// Before an installation: nothing the student wrote may get lost (docs/specs/UPDATES.md §5.3). Without Svelte, for the tests.
import type { PreparedResult } from "../bindings/PreparedResult";
import type { UpdatePrepare } from "../bindings/UpdatePrepare";
import type { UpdateState } from "../bindings/UpdateState";

export type Question = Pick<UpdatePrepare, "token" | "reason">;
type Ways = {
  /** What is not saved: forms, and editors that could not save. */
  drafts: () => object[];
  /** Resolves when the editors have saved, at the latest after so many milliseconds. */
  settled: (limit: number) => Promise<unknown>;
  answer: (token: number, result: PreparedResult) => void;
  /** The question opens or goes. */
  ask: (question?: Question) => void;
  /** Nothing more can be written, or it can again. Resolves when the page shows it. */
  lock: (isLocked: boolean) => Promise<unknown>;
};

/** For the editors when nobody else sets a limit. */
const SAVES = 10_000;

export class Preparation {
  #ways: Ways;
  #question?: Question;
  /** The request that is being worked on. Undefined: the back-end no longer waits. */
  #token?: number;
  /** The newest request that was heard. The back-end repeats it until it has an answer; the numbers only grow. */
  #heard = 0;
  /** Of the newest state that was heard. */
  #revision = 0;

  constructor(ways: Ways) {
    this.#ways = ways;
  }
  #ask(question?: Question) {
    this.#question = question;
    this.#ways.ask(question);
  }
  /**
   * Input stops first, which also ends what an input method is composing; then the editors save; only then it is known what is
   * unsaved. From "ready" on the back-end closes everything, which takes some seconds: what was typed then would go with the window.
   * Gives whether that was the answer. Otherwise the page is in the student's hands again.
   */
  async #close(token: number, limit: number, givenUp: object[] = []) {
    this.#token = token;
    await this.#ways.lock(true);
    await this.#ways.settled(limit);
    if (this.#token !== token) return true; // given up meanwhile, and unlocked by `now`
    if (this.#ways.drafts().every((draft) => givenUp.includes(draft))) {
      this.#ways.answer(token, "ready");
      return true;
    }
    await this.#ways.lock(false);
    return this.#token !== token;
  }

  /** `left`: milliseconds until the back-end stops waiting for an answer. */
  async asked({ token, reason }: Question, left = SAVES) {
    if (token <= this.#heard) return;
    this.#heard = token;
    if (this.#question) this.#ask();
    // One second for the way of the answer.
    if (await this.#close(token, left - 1_000)) return;
    // Nobody is at the window to answer.
    if (reason === "tray") return this.#ways.answer(token, "unsaved");
    this.#ask({ token, reason });
    // The back-end now waits for the student, and brings the window if it is closed.
    this.#ways.answer(token, "asking");
  }

  /** "keep": go on writing. "drop": give up what is open now. "saved": nothing is unsaved any more. */
  async choose(choice: "keep" | "drop" | "saved") {
    const question = this.#question;
    if (!question) return;
    const givenUp = choice === "drop" ? this.#ways.drafts() : [];
    this.#ask();
    if (choice === "keep" || !(await this.#close(question.token, SAVES, givenUp))) this.#ways.answer(question.token, "cancelled");
  }

  /**
   * The state of the back-end, as soon as it is known: any other than "preparing" ends the preparation. States can arrive in the
   * wrong order, and one from before the preparation must not end it. Without `revision` it is a failure of our own.
   */
  now(state: UpdateState, revision = this.#revision) {
    if (revision < this.#revision) return;
    this.#revision = revision;
    if (state === "preparing") return;
    this.#token = undefined;
    if (this.#question) this.#ask();
    void this.#ways.lock(false);
  }
}
