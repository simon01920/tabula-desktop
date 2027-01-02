// What can be put into a note: one list for the slash menu, the Insert panel and the toolbar.
import type { Attrs } from "@tiptap/pm/model";
import type { EditorState } from "@tiptap/pm/state";
import type { IconName } from "../ui/icons";
import { whyNot, type Group, type Kind } from "./actions.ts";

export type Item = {
  id: string;
  icon: IconName;
  /** Its words after the slash; the first is shown. The commands stay English in every language (EDITOR §2). */
  commands: string[];
  /** Makes the line another kind of block. */
  kind?: Kind;
  /** Puts in this node. */
  node?: { type: string; attrs?: Attrs };
  /** Opens a form or a file dialog first. */
  asks?: "homework" | "formula" | "image" | "file" | "embed" | "page";
  /** Text key: why it does nothing yet, everywhere. */
  reason?: string;
};
const kind = (kind: Kind, commands: string[]): Item => ({ id: kind, icon: kind, commands, kind });
const item = (item: Item) => item;

export const items = {
  homework: item({ id: "homework", icon: "tasks", commands: ["homework"], asks: "homework" }),
  exam: item({ id: "exam", icon: "exams", commands: ["exam"], reason: "editor.soon" }),
  flashcards: item({ id: "flashcards", icon: "flashcards", commands: ["flashcards"], reason: "editor.soon" }),
  text: kind("text", ["text"]),
  heading1: kind("heading1", ["h1", "heading"]),
  heading2: kind("heading2", ["h2", "heading"]),
  heading3: kind("heading3", ["h3", "heading"]),
  bullets: kind("bullets", ["bullet", "list"]),
  numbers: kind("numbers", ["numbered", "list"]),
  checklist: kind("checklist", ["todo", "checklist", "list"]),
  quote: kind("quote", ["quote"]),
  callout: kind("callout", ["callout"]),
  toggle: kind("toggle", ["toggle"]),
  code: kind("code", ["code"]),
  table: item({ id: "table", icon: "timetable", commands: ["table"], node: { type: "table" } }),
  formula: item({ id: "formula", icon: "formula", commands: ["math", "chem", "formula"], asks: "formula" }),
  image: item({ id: "image", icon: "image", commands: ["image"], asks: "image" }),
  file: item({ id: "file", icon: "file", commands: ["file"], asks: "file" }),
  embed: item({ id: "embed", icon: "globe", commands: ["embed", "website", "video"], asks: "embed" }),
  pageLink: item({ id: "pageLink", icon: "page", commands: ["link"], asks: "page" }),
  cue: item({ id: "cue", icon: "preview", commands: ["cue"], node: { type: "cueBlock" } }),
  divider: item({ id: "divider", icon: "minimise", commands: ["divider"], node: { type: "horizontalRule" } }),
};

/** The order of the approved picture; the rest behind it. */
export const slashGroups: { key: string; items: Item[] }[] = [
  { key: "editor.group.school", items: [items.homework, items.exam] },
  { key: "editor.group.blocks", items: [items.table, items.heading1, items.heading2, items.heading3, items.bullets, items.numbers, items.checklist, items.toggle, items.callout, items.cue, items.quote, items.pageLink, items.text] },
  { key: "editor.group.media", items: [items.formula, items.code, items.image, items.file, items.embed, items.divider] },
];
export const panelGroups: { key?: string; items: Item[] }[] = [
  { items: [items.homework, items.exam, items.flashcards] },
  { key: "editor.group.text", items: [items.text, items.heading1, items.checklist, items.toggle, items.callout, items.cue, items.pageLink] },
  { key: "editor.group.media", items: [items.table, items.image, items.file, items.embed, items.formula, items.code, items.divider] },
];

export const bare = (text: string) => text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
/** Best first: the command itself, then one that begins with it, then a name that does, then one that has it. */
export function matching(query: string, nameOf: (item: Item) => string): Item[] {
  const wanted = bare(query);
  const rank = (item: Item) => {
    const name = bare(nameOf(item));
    if (item.commands[0] === wanted) return 0;
    if (item.commands.some((command) => command.startsWith(wanted))) return 1;
    if (name.startsWith(wanted)) return 2;
    return name.includes(wanted) ? 3 : 4;
  };
  return slashGroups.flatMap(({ items }) => items).map((item) => ({ item, at: rank(item) })).filter(({ at }) => at < 4).sort((a, b) => a.at - b.at).map(({ item }) => item);
}

/** A link stands in a line, so it goes where marks go. */
const groupOf = ({ id, kind }: Item): Group => (id === "pageLink" ? "marks" : id === "table" || id === "divider" ? id : ["bullets", "numbers", "checklist"].includes(id) ? "lists" : kind ? "style" : "insert");
/** Text key: why it cannot be put here now. */
export const whyNotHere = (item: Item, state: EditorState, canKeepFiles: boolean): string | undefined =>
  item.reason ?? (item.asks === "page" && "$anchorCell" in state.selection ? "editor.why.cells" : undefined) ?? ((item.asks === "image" || item.asks === "file") && !canKeepFiles ? "editor.why.files" : whyNot(state, groupOf(item)));
