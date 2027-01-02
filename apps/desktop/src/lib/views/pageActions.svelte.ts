// What can be done with a page from anywhere: every write is one of the note commands, and Undo takes it back.
import { goto } from "$app/navigation";
import type { Component } from "svelte";
import { SvelteMap } from "svelte/reactivity";
import { resolve } from "$app/paths";
import { page as at } from "$app/state";
import type { PageView } from "../bindings/PageView";
import { createPage, deletePage, page as pageOfId, pageExcerpts, starPage } from "../commands";
import { settleNotes } from "../editor/leaving.ts";
import { getLocale, langOf, t } from "../i18n/index.svelte";
import { load } from "./load.svelte";
import { rescueFocus } from "./nav";
import { family } from "./pages.ts";
import { planner } from "./planner.svelte";

/** The form that a menu or a key asked for (PageDialogs.svelte). */
class Asked {
  value = $state.raw<{ kind: "rename" | "move"; page: PageView; all: PageView[] }>();
}
export const asked = new Asked();

/** A dialog that a menu asked for, wherever it was opened from (PageDialogs.svelte). It gets `onclose` there. */
class Opened {
  value = $state.raw<{ is: Component<any>; props: Record<string, unknown> }>(); // eslint-disable-line @typescript-eslint/no-explicit-any
}
export const opened = new Opened();
export const open = <Props extends { onclose: () => void }>(is: Component<Props>, props: Omit<Props, "onclose">) => (opened.value = { is: is as unknown as Component<any>, props: props as Record<string, unknown> }); // eslint-disable-line @typescript-eslint/no-explicit-any

/** What was in a note when it was left: the lists show it at once, before the search index has it. */
export const justWritten = new SvelteMap<string, string>();
/** How each page begins. Call during component setup. */
export function pageTexts() {
  const stored = load(pageExcerpts, 5_000);
  const texts = $derived(new SvelteMap([...(stored.data?.pages.map((item) => [item.id, item.text] as const) ?? []), ...justWritten]));
  return {
    get current() {
      return texts;
    },
  };
}

export const pageHref = (id: string) => resolve("/page/[id]", { id });

/** The subject that is open: its own page, or that of the open note. Without one the new page is unfiled. */
async function openSubject() {
  if (at.route.id === "/subject/[id]") return at.params.id;
  if (at.route.id === "/page/[id]") return pageOfId(at.params.id ?? "").then((found) => found.page.subjectId ?? undefined, () => undefined);
}

/** Made at once and opened with the title ready to type (`?new`, NotePage.svelte). */
let isMaking = false;
export async function newPage(where?: { subjectId?: string; parentPageId?: string }) {
  if (isMaking) return;
  isMaking = true;
  try {
    await make(where);
  } finally {
    isMaking = false;
  }
}
async function make(where?: { subjectId?: string; parentPageId?: string }) {
  const { subjectId, parentPageId } = where ?? { subjectId: await openSubject(), parentPageId: undefined };
  const form = { title: "", icon: null, paper: null, subjectId: subjectId ?? null, parentPageId: parentPageId ?? null, spellLanguage: getLocale() };
  const answer = await planner.page(() => createPage(form), true);
  // eslint-disable-next-line svelte/no-navigation-without-resolve -- resolved, with a word added
  if (answer?.status === "saved") await goto(`${pageHref(answer.id)}?new`);
}

/** An open note stores what it has first: a deleted page takes nothing any more. */
export async function settled() {
  if (await settleNotes()) return true;
  planner.toast = { text: t("pages.unsaved"), lang: langOf("pages.unsaved"), isProblem: true };
  return false;
}

/** Away from a page that is gone, to where it was. */
let isLeaving = false;
export async function leavePage(subjectId: string | null) {
  if (isLeaving) return; // the action that deleted it and the open note both see that it is gone
  isLeaving = true;
  try {
    await goto(subjectId ? resolve("/subject/[id]", { id: subjectId }) : resolve("/notes"));
  } finally {
    isLeaving = false;
  }
  // The list may need a moment for its heading.
  rescueFocus(() => null);
}

export async function trashPage(page: PageView, all: PageView[]) {
  if (!(await settled())) return;
  const gone = family(all, page.id);
  const answer = await planner.page(() => deletePage(page.id));
  if (answer?.status !== "saved") return;
  if (at.route.id === "/page/[id]" && gone.has(at.params.id ?? "")) await leavePage(page.subjectId);
  else rescueFocus(() => null);
}

export const toggleStar = (page: PageView) => planner.page(() => starPage(page.id, !page.isStarred));
