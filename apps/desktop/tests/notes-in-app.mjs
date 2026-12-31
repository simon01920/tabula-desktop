// Notes for the checks of the running app: made through its own commands, so that they are in its real storage.
import { execFileSync } from "node:child_process";
import { join } from "node:path";

/** What to write into a note, as one update of Yjs in base64. In a process of its own: the editor needs a browser's globals. */
export const update = (name, ...args) => execFileSync(process.execPath, ["--no-warnings", join(import.meta.dirname, "encode.ts"), name, ...args.map(String)], { encoding: "utf8", maxBuffer: 1 << 28, windowsHide: true });

/** Resolves to the ID of the page. `js` runs an expression in the page. */
export const makeNote = (js, title, content, more = {}) =>
  js(`(async () => {
    const { invoke } = window.__TAURI_INTERNALS__;
    const { id } = await invoke("create_page", { form: ${JSON.stringify({ title, icon: null, paper: null, subjectId: null, parentPageId: null, spellLanguage: "en", ...more })} });
    const update = ${JSON.stringify(content ?? "")};
    if (!update) return id;
    const { session } = await invoke("open_note", { id });
    const answer = await invoke("write_note", { session, first: 0, operations: [{ id: crypto.randomUUID(), update, isEdit: true }] });
    if (answer.status !== "stored") throw new Error(JSON.stringify(answer));
    await invoke("close_note", { session });
    return id;
  })()`);

/** From now on, until the page is loaded again, `command` is answered with this. `error`: it fails with it. Without both it works again. */
export const answerWith = (js, command, { answer, error } = {}) =>
  js(`(() => {
    window.realFetch ??= window.fetch;
    window.faults ??= {};
    window.faults[${JSON.stringify(command)}] = ${JSON.stringify(answer ?? error ?? null)} && new Response(${JSON.stringify(JSON.stringify(answer ?? error ?? null))}, { headers: { "content-type": "application/json", "Tauri-Response": ${JSON.stringify(error ? "error" : "ok")} } });
    window.fetch = (address, ...rest) => {
      const fault = window.faults[decodeURIComponent(String(address).split("/").at(-1))];
      return fault ? Promise.resolve(fault.clone()) : window.realFetch(address, ...rest);
    };
  })()`);
