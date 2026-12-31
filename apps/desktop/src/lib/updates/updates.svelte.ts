// The one place that hears the updater. Everything it decides is Rust's; here is only when the student sees it.
import { flushSync, tick } from "svelte";
import type { CommandError } from "../bindings/CommandError";
import type { UpdateStatus } from "../bindings/UpdateStatus";
import { onUpdateChanged, onUpdatePrepare, updateCheck, updateDownload, updateLater, updateOpenPage, updatePrepared, updateRestart, updateStatus } from "../commands";
import { t } from "../i18n/index.svelte";
import { drafts, settled } from "./drafts";
import { Hold } from "./hold";
import { footOf, spokenOf, type Act } from "./logic";
import { Preparation, type Question } from "./prepare";

const PAUSE = 2_000;
const refuse = (event: Event) => {
  event.preventDefault();
  event.stopImmediatePropagation();
};
const isField = (target: EventTarget | null) => target instanceof Element && target.matches("input:not([type=checkbox]), textarea, [contenteditable]");

class Updates {
  status = $state.raw<UpdateStatus>();
  foot = $derived(this.status && footOf(this.status));
  spoken = $state("");
  /** The status could not be read at all. */
  error = $state.raw<CommandError>();
  /** An installation waits, and something is not saved. */
  question = $state.raw<Question>();
  /** The app is about to close for the installation: it takes no more input. */
  isLeaving = $state(false);
  #hold = new Hold(document);
  preparation = new Preparation({
    drafts,
    settled,
    answer: (token, result) => {
      if (result === "ready") this.spoken = t("updates.head.preparing");
      updatePrepared(token, result).catch(() => this.preparation.now("failed"));
    },
    ask: (question) => {
      this.question = question;
      flushSync(); // its dialog is gone, and the focus back in the form, before `lock` remembers the field
    },
    lock: async (isLocked) => {
      if (isLocked === this.#hold.isHeld) return;
      if (isLocked) this.#hold.take();
      else this.spoken = ""; // or the same words would not be spoken the next time
      this.isLeaving = isLocked;
      // Also what the fields still had to say when they were left.
      await tick();
      if (!isLocked) this.#hold.give();
    },
  });
  #typedAt = 0;
  #waiting?: ReturnType<typeof setTimeout>;
  #next?: UpdateStatus;
  /** The student started what happens now. */
  #isAsked = false;

  constructor() {
    addEventListener("input", (event) => isField(event.target) && (this.#typedAt = Date.now()), true);
    // `inert` does not reach the shortcuts of the window.
    for (const type of ["keydown", "beforeinput", "pointerdown", "click", "paste", "drop"]) addEventListener(type, (event) => this.isLeaving && refuse(event), true);
    new MutationObserver(() => this.#hold.cover()).observe(document, { subtree: true, attributeFilter: ["open"] });
    onUpdateChanged((status) => {
      this.preparation.now(status.state, status.revision); // not delayed by typing
      this.#hear(status);
    }).catch(() => {});
    onUpdatePrepare((request) => this.preparation.asked(request, request.deadline - Date.now())).catch(() => {});
  }
  /** At the start, and again in another language: the notes come in it. */
  ask(language: string) {
    updateStatus(language).then(
      (status) => this.#show(status),
      (error: CommandError) => (this.error = error),
    );
  }

  /** Nothing new appears while the student types: it waits for a pause. */
  #hear(status: UpdateStatus) {
    this.#next = status;
    clearTimeout(this.#waiting);
    const wait = this.#typedAt + PAUSE - Date.now();
    if (wait <= 0) this.#show(status);
    else this.#waiting = setTimeout(() => this.#next && this.#hear(this.#next), wait);
  }
  #show(status: UpdateStatus) {
    if (this.status && status.revision < this.status.revision) return;
    const words = spokenOf(this.status, status, this.#isAsked);
    if (words.length) this.spoken = words.map(([key, ...args]) => t(key, ...args)).join(". ");
    if (["idle", "ready", "failed", "scheduled"].includes(status.state)) this.#isAsked = false;
    this.status = status;
    this.error = undefined;
  }

  async send(command: () => Promise<UpdateStatus>) {
    try {
      const status = await command();
      this.#show(status);
      return status;
    } catch {
      // It never fails for a reason of the update (UPDATES §5.6); the status stays what it is.
    }
  }
  async act(act: Exclude<Act, "close">): Promise<UpdateStatus | undefined> {
    if (act === "page") return void updateOpenPage("download").catch(() => {});
    this.#isAsked = act !== "later";
    return this.send({ later: updateLater, download: updateDownload, restart: updateRestart, check: updateCheck }[act]);
  }
}
export const updates = new Updates();
