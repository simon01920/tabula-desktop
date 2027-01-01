// What the student sees of export and import: the file field, and a line that says what happened.
import { goto } from "$app/navigation";
import { resolve } from "$app/paths";
import * as commands from "../commands";
import type { Note } from "../editor/note.svelte.ts";
import { getLocale, langOf, region, t } from "../i18n/index.svelte";
import { planner } from "../views/planner.svelte";

// The subject's page starts an import: the editor and the parser are loaded only when one is wanted.

/** A file that the parser cannot read in this time is refused; the window stays free meanwhile. */
const PARSE_MS = 10_000;
async function parse(text: string) {
  const { within } = await import("./lex.ts");
  return within(new Worker(new URL("./lex.worker.ts", import.meta.url), { type: "module" }), text, PARSE_MS);
}

const say = (key: string, isProblem = false, ...args: string[]) => (planner.toast = { text: t(key, ...args), lang: langOf(key), isProblem, isLong: true });

let isBusy = false;
export async function exportMarkdown(note: Note) {
  const { editor } = note;
  // A note that is only shown has no editor; one that is pasting is not whole yet. Both say why.
  if (!editor || note.paste !== undefined) return void (note.locked && say(note.locked, true));
  if (isBusy) return;
  isBusy = true;
  try {
    const { exportNote } = await import("./files.ts");
    const answer = await exportNote(editor.state.doc, note.page.id, note.page.title.trim() || t("editor.untitled"), commands, t);
    if (answer.status === "failed") say("formats.export.failed", true);
    if (answer.status !== "done") return;
    if (!answer.lost.length) return say("formats.saved");
    say("formats.saved.lost", false, new Intl.ListFormat(region(), { type: "unit" }).format(answer.lost.map((item) => t(`formats.lost.${item}`))));
  } catch {
    say("formats.export.failed", true);
  } finally {
    isBusy = false;
  }
}

/** The system's own dialog, through a file field: the page never learns a path. */
export function importMarkdown(subjectId: string) {
  const field = document.createElement("input");
  field.type = "file";
  field.accept = ".md,.markdown,text/markdown";
  field.onchange = async () => {
    const [file] = field.files ?? [];
    if (!file) return;
    say("formats.reading"); // it can take ten seconds
    const read = async () => {
      const [{ blocks, schemaOf }, { importFile }] = await Promise.all([import("../editor/schema.ts"), import("./files.ts")]);
      return importFile(file, subjectId, getLocale(), schemaOf(blocks({ words: t })), commands, parse);
    };
    const answer = await read().catch(() => ({ refused: "failed" as const }));
    if ("refused" in answer) return void say(`formats.refused.${answer.refused}`, true);
    planner.version++;
    if (answer.frontMatter) say("formats.imported.frontMatter");
    else planner.toast = undefined;
    await goto(resolve("/page/[id]", { id: answer.id }));
  };
  field.click();
}
