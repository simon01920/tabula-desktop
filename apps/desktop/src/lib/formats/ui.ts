// What the student sees of export and import: the file field, and a line that says what happened.
import { goto } from "$app/navigation";
import { resolve } from "$app/paths";
import * as commands from "../commands";
import type { Note } from "../editor/note.svelte.ts";
import { getLocale, langOf, region, t } from "../i18n/index.svelte";
import { planner } from "../views/planner.svelte";
import type { Format } from "./files.ts";
import { paper } from "./paper.svelte.ts";

// The subject's page starts an import: the editor and the parser are loaded only when one is wanted.

/** A file that the parser cannot read in this time is refused; the window stays free meanwhile. */
const PARSE_MS = 10_000;
async function parse(text: string) {
  const { within } = await import("./lex.ts");
  return within(new Worker(new URL("./lex.worker.ts", import.meta.url), { type: "module" }), text, PARSE_MS);
}

const say = (key: string, isProblem = false, ...args: string[]) => (planner.toast = { text: t(key, ...args), lang: langOf(key), isProblem, isLong: true });

/** Every export the app offers; the page's menu and the palette read it. A name that is a key is translated. */
export const formats: Format[] = [
  {
    id: "md",
    name: "Markdown",
    extension: "md",
    make: async (doc, facts) => {
      const { text, files, lost } = (await import("./export.ts")).toMarkdown(doc, facts);
      return { data: text, files, lost };
    },
  },
  { id: "docx", name: "Word", extension: "docx", pictures: "word", make: async (doc, facts) => (await import("./docx.ts")).toDocx(doc, facts) },
  { id: "txt", name: "formats.name.text", extension: "txt", make: async (doc, facts) => (await import("./text.ts")).toText(doc, facts) },
  { id: "html", name: "formats.name.web", extension: "html", pictures: "any", make: async (doc, facts) => (await import("./html.ts")).toHtml(doc, facts) },
  { id: "pdf", name: "PDF", extension: "pdf", pictures: "paper", make: async (doc, facts) => (await import("./print.ts")).toPdf(doc, facts, { ...paper }, commands.pagePdf) },
];
/** Not in the list: it writes no file. */
const printing: Format = { id: "print", name: "", extension: "", pictures: "paper", make: async (doc, facts) => (await import("./print.ts")).print(doc, facts, { ...paper }, commands.printPage) };
export const formatName = (format: Format) => (format.name.startsWith("formats.") ? t(format.name) : format.name);

const FAILED: Record<string, string> = { inUse: "formats.export.inUse", tooLarge: "formats.export.tooLarge", diskFull: "formats.export.disk" };
/** A quick export says nothing until it is done; a long one says that it runs, until then. */
const SLOW_MS = 400;

/** What is under way. */
let running: Format | undefined;
export async function exportAs(note: Note, wanted: Format) {
  // macOS makes a PDF only in its print dialog.
  const format = wanted.id === "pdf" && /Mac/.test(navigator.userAgent) ? printing : wanted;
  const isPrint = format === printing;
  const { editor } = note;
  // A note that is only shown has no editor; one that is pasting is not whole yet. Both say why.
  if (!editor || note.paste !== undefined) return void (note.locked && say(note.locked, true));
  const tell = () => {
    const key = running === printing ? "formats.preparing" : "formats.exporting";
    planner.toast = { text: t(key), lang: langOf(key), stays: true };
  };
  if (running) return void tell();
  running = format;
  const failed = isPrint ? "formats.print.failed" : "formats.export.failed";
  const slow = setTimeout(tell, SLOW_MS);
  try {
    const { exportNote } = await import("./files.ts");
    const page = { id: note.page.id, title: note.page.title.trim() || t("editor.untitled"), language: note.page.spellLanguage ?? getLocale() };
    const answer = await exportNote(format, editor.state.doc, page, isPrint ? { ...commands, exportFile: async () => ({ status: "done" }) } : commands, t);
    if (answer.status === "failed") return say(FAILED[answer.reason ?? ""] ?? failed, true);
    if (wanted !== format) return say("formats.pdf.dialog");
    if (isPrint) {
      clearTimeout(slow);
      if (planner.toast?.stays) planner.toast = undefined;
      return await (await import("./print.ts")).printed;
    }
    if (answer.status !== "done") return;
    if (!answer.lost.length) return say("formats.saved", false, formatName(format));
    say("formats.saved.lost", false, formatName(format), new Intl.ListFormat(region(), { type: "unit" }).format(answer.lost.map((item) => t(`formats.lost.${item}`))));
  } catch (error) {
    say(FAILED[(error as Error).message] ?? failed, true);
  } finally {
    clearTimeout(slow);
    if (planner.toast?.stays) planner.toast = undefined;
    running = undefined;
  }
}
/** Ctrl+P, the page's menu, the palette and the note's panel. */
export const printNote = (note: Note) => exportAs(note, printing);
/** The button of the note's panel. */
export const exportMarkdown = (note: Note) => exportAs(note, formats[0]);

/** The system's own dialog, through a file field: the page never learns a path. */
export function importMarkdown(subjectId: string) {
  const field = document.createElement("input");
  field.type = "file";
  field.accept = ".md,.markdown,text/markdown";
  field.onchange = async () => {
    const [file] = field.files ?? [];
    if (!file) return;
    planner.toast = { text: t("formats.reading"), lang: langOf("formats.reading"), stays: true }; // it can take ten seconds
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
