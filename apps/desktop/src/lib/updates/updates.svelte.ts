// The one place that hears the updater. Everything it decides is Rust's; here is only when the student sees it.
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { CommandError } from "../bindings/CommandError";
import type { UpdateStatus } from "../bindings/UpdateStatus";
import { onUpdateChanged, onUpdatePrepare, updateCheck, updateDownload, updateLater, updateOpenPage, updatePrepared, updateRestart, updateStatus } from "../commands";
import { t } from "../i18n/index.svelte";
import { drafts } from "./drafts";
import { footOf, spokenOf, type Act } from "./logic";
import { Preparation, type Question } from "./prepare";

const PAUSE = 2_000;
const isField = (target: EventTarget | null) => target instanceof Element && target.matches("input:not([type=checkbox]), textarea, [contenteditable]");

class Updates {
  status = $state.raw<UpdateStatus>();
  foot = $derived(this.status && footOf(this.status));
  spoken = $state("");
  /** The status could not be read at all. */
  error = $state.raw<CommandError>();
  /** An installation waits, and something is not saved. */
  question = $state.raw<Question>();
  preparation = new Preparation({
    drafts,
    answer: (token, result) => void updatePrepared(token, result).catch(() => {}),
    restart: async () => (await this.act("restart"))?.state,
    quit: () => void getCurrentWindow().close(),
    ask: (question) => (this.question = question),
  });
  #typedAt = 0;
  #waiting?: ReturnType<typeof setTimeout>;
  #next?: UpdateStatus;
  /** The student started what happens now. */
  #isAsked = false;

  constructor() {
    addEventListener("input", (event) => isField(event.target) && (this.#typedAt = Date.now()), true);
    onUpdateChanged((status) => this.#hear(status)).catch(() => {});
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
    // It was this window that said "unsaved", and the question about it is still open.
    if (status.error?.code === "unsaved" && this.preparation.isAsking) status = { ...status, error: null };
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
