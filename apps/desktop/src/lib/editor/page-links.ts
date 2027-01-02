// A link from a note to a page (`pageChip`): what `[[` takes, which pages are offered, and the one step that puts the chip in.
import type { Node } from "@tiptap/pm/model";
import { TextSelection } from "@tiptap/pm/state";
import type { PageView } from "../bindings/PageView";
import type { SinglePage } from "../bindings/SinglePage";
import { edited } from "../views/pages.ts";
import type { Change } from "./actions.ts";
import { bare } from "./insert.ts";

/** What follows `[[` and can still be a title; else it is just text. */
export const isLinkQuery = (query: string, $from: { parent: Node; marks: () => readonly { type: { name: string } }[] }) =>
  query.length <= 100 && !/[[\]]/.test(query) && !$from.parent.type.spec.code && !$from.marks().some((mark) => mark.type.name.startsWith("code"));

/** Not the note itself. Titles that begin with what is typed come first, then the recent ones. */
export function linkable(pages: PageView[], own: string, query: string, most: number): PageView[] {
  const wanted = bare(query.trim());
  const rank = (page: PageView) => (bare(page.title).startsWith(wanted) ? 0 : 1);
  return pages
    .filter((page) => page.id !== own && page.kind !== "template" && bare(page.title).includes(wanted))
    .sort((a, b) => (wanted ? rank(a) - rank(b) : 0) || edited(b) - edited(a))
    .slice(0, most);
}

/** One ID in two spellings is one page: a chip holds the lower case, and is compared so. */
export const pageOf = (pages: PageView[] | undefined, id: string | null | undefined) => pages?.find((page) => page.id.toLowerCase() === id?.toLowerCase());

/** What the student would miss, had the page gone: anything written or changed since it was made. */
const marks = ({ page, isDeleted }: SinglePage) => JSON.stringify([isDeleted, page.title, page.lastEditedAt, page.subjectId, page.parentPageId, page.isStarred, page.icon, page.paper]);

/**
 * Pages that were made for a link. Undo of the link takes its page to "Recently deleted", unless it was changed since, and
 * redo restores it. One after the other, however fast the keys come. `remove` and `restore` answer whether they did it.
 */
export function madePages(does: {
  read: (id: string) => Promise<SinglePage>;
  /** Whether other pages stand below it. */
  hasChildren: (id: string) => Promise<boolean>;
  remove: (id: string) => Promise<boolean>;
  restore: (id: string) => Promise<boolean>;
  say: (what: "undone" | "kept") => void;
}) {
  const made = new Map<string, string>();
  const removed = new Set<string>();
  let turn = Promise.resolve();
  const next = (step: () => Promise<void>) => (turn = turn.then(step).catch(() => {}));
  return {
    made: (id: string) => next(async () => void made.set(id, marks(await does.read(id)))),
    undone: (id: string) =>
      next(async () => {
        const now = await does.read(id);
        if (now.isDeleted) return; // the student has put it there already
        const untouched = marks(now) === made.get(id) && !(await does.hasChildren(id));
        if (!untouched) return does.say("kept");
        if (!(await does.remove(id))) return;
        removed.add(id);
        does.say("undone");
      }),
    redone: (id: string) =>
      next(async () => {
        if (removed.has(id) && (await does.restore(id))) removed.delete(id);
      }),
  };
}

/** The chip in place of `range`, else of the selection, and a space after it, unless one is there. */
export const linkTo = (pageId: string, range?: { from: number; to: number }): Change => ({ doc, schema }, tr) => {
  if (range) tr.setSelection(TextSelection.create(doc, range.from, range.to));
  tr.replaceSelectionWith(schema.nodes.pageChip.create({ pageId: pageId.toLowerCase() }), false);
  const { nodeAfter } = tr.selection.$from;
  if (nodeAfter?.isText && /^\s/.test(nodeAfter.text!)) tr.setSelection(TextSelection.create(tr.doc, tr.selection.from + 1));
  else tr.insertText(" ");
  tr.scrollIntoView();
  return true;
};
