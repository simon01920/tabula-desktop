// What the palette and the search page share: the hits of what is typed, and where each leads.
import { SvelteMap } from "svelte/reactivity";
import { resolve } from "$app/paths";
import type { CommandError } from "../bindings/CommandError";
import type { SearchHit } from "../bindings/SearchHit";
import { library, pages, search } from "../commands";
import { load } from "./load.svelte";
import type { IconName } from "../ui/icons";

export const kinds: Record<string, IconName> = { page: "page", subject: "notes", task: "tasks", exam: "exams" };
export const groupKeys = { subject: "nav.subjects", page: "pages.group.notes", task: "tasks.title", exam: "exams.title" } as const;
export const hitHref = ({ kind, id }: SearchHit) =>
  kind === "page" ? resolve("/page/[id]", { id }) : kind === "subject" ? resolve("/subject/[id]", { id }) : kind === "task" ? resolve(`/tasks?task=${id}`) : resolve(`/exams?exam=${id}`);

/** The hits of the index, in its order. `of`: what they answer; until it is what stands in the field, they are the word before's. */
export function finding(query: () => string) {
  let hits = $state.raw<SearchHit[]>();
  let error = $state.raw<CommandError>();
  let isComplete = $state(true);
  let isBusy = $state(false);
  /** What `hits` answer. */
  let of = $state("");
  $effect(() => {
    const asked = query().trim();
    let live = true;
    if (!asked) return void ([hits, error, isBusy, of] = [undefined, undefined, false, ""]);
    isBusy = true;
    const wait = setTimeout(() => {
      search(asked, 200).then(
        (answer) => {
          if (!live) return;
          hits = answer.hits.filter((hit) => hit.kind in kinds);
          [error, isComplete, isBusy, of] = [undefined, answer.isComplete, false, asked];
        },
        (reason) => live && ([error, isBusy] = [reason, false]),
      );
    }, 120);
    return () => {
      live = false;
      clearTimeout(wait);
    };
  });
  return {
    get hits() { return hits; },
    get error() { return error; },
    get isComplete() { return isComplete; },
    get isBusy() { return isBusy; },
    get of() { return of; },
  };
}

/** Where a hit is (DESIGN_SYSTEM §8.2): the subject of a page, and for a subject its own emblem. Call during component setup. */
export function places() {
  const notes = load(() => pages({ kind: "library" }), 60_000);
  const all = load(library, 60_000);
  const subjects = $derived(new SvelteMap(all.data?.subjects.map((item) => [item.subject.id, item.subject])));
  const owners = $derived(new SvelteMap(notes.data?.pages.map((item) => [item.id, item.subjectId])));
  return {
    emblem: ({ kind, id }: { kind: string; id: string }) => (kind === "subject" ? subjects.get(id) : undefined),
    of: ({ kind, id }: { kind: string; id: string }) => (kind === "page" ? (subjects.get(owners.get(id) ?? "")?.name ?? "") : ""),
  };
}
