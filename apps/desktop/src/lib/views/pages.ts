// What the lists of pages share: order, the first line, who is below whom, and the rows of the sidebar's tree.
import type { PageView } from "../bindings/PageView";
import type { SubjectView } from "../bindings/SubjectView";

export const edited = (page: PageView) => page.lastEditedAt ?? page.createdAt;
export type Sort = "title" | "updated" | "created";

/** Dates newest first, titles from A; `isReversed` turns it round. */
export function sortPages(pages: PageView[], by: Sort, isReversed = false, language?: string): PageView[] {
  const order = {
    title: (a: PageView, b: PageView) => a.title.localeCompare(b.title, language),
    updated: (a: PageView, b: PageView) => edited(b) - edited(a),
    created: (a: PageView, b: PageView) => b.createdAt - a.createdAt,
  }[by];
  const sorted = [...pages].sort((a, b) => order(a, b) || a.id.localeCompare(b.id));
  return isReversed ? sorted.reverse() : sorted;
}

export const firstLine = (text = "") => text.split("\n").map((line) => line.trim()).find(Boolean) ?? "";

/** The page and everything below it. */
export function family(pages: PageView[], id: string): Set<string> {
  const ids = new Set([id]);
  for (let size = 0; size < ids.size; ) {
    size = ids.size;
    for (const page of pages) if (page.parentPageId && ids.has(page.parentPageId)) ids.add(page.id);
  }
  return ids;
}

export type TreeRow = { id: string; level: number; parent?: string; hasChildren: boolean; isOpen: boolean } & ({ subject: SubjectView; page?: undefined } | { page: PageView; subject?: undefined });

/** The subjects, and below each open one its pages and theirs. `pages`: a tree in reading order, as `pages` answers. */
export function treeRows(subjects: SubjectView[], pages: PageView[], open: ReadonlySet<string>): TreeRow[] {
  const parents = new Set(pages.map((page) => page.parentPageId));
  return subjects.flatMap((subject) => {
    const own = pages.filter((page) => page.subjectId === subject.id);
    const isOpen = open.has(subject.id);
    const rows: TreeRow[] = [{ id: subject.id, level: 1, subject, hasChildren: own.length > 0, isOpen: isOpen && own.length > 0 }];
    if (!isOpen) return rows;
    let closedAt = Infinity;
    for (const page of own) {
      if (page.level > closedAt) continue;
      const hasChildren = parents.has(page.id);
      closedAt = hasChildren && !open.has(page.id) ? page.level : Infinity;
      rows.push({ id: page.id, level: page.level + 2, parent: page.parentPageId ?? subject.id, page, hasChildren, isOpen: hasChildren && open.has(page.id) });
    }
    return rows;
  });
}

const GROUPS = ["subject", "page", "task", "exam"] as const;
export type Group = (typeof GROUPS)[number];
type Titled = { kind: string; title: { text: string }[] };
export const isExact = (hit: Titled, query: string) => hit.title.map((part) => part.text).join("").trim().toLocaleLowerCase() === query.trim().toLocaleLowerCase();
/** Hits by kind, subjects first; in each the exact title first and then the index's own order. */
export const groupHits = <T extends Titled>(hits: T[], query: string): { kind: Group; hits: T[] }[] =>
  GROUPS.map((kind) => {
    const own = hits.filter((hit) => hit.kind === kind);
    return { kind, hits: [...own.filter((hit) => isExact(hit, query)), ...own.filter((hit) => !isExact(hit, query))] };
  }).filter((group) => group.hits.length);
