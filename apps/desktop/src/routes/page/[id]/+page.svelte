<script lang="ts">
  import { page } from "$app/state";
  import type { CommandError } from "../../../lib/bindings/CommandError";
  import { Note, takeLeft } from "../../../lib/editor/note.svelte";
  import type { OpenedNote } from "../../../lib/editor/store";
  import { openStore } from "../../../lib/editor/trial";
  import Failure from "../../../lib/views/Failure.svelte";
  import NotePage from "../../../lib/views/NotePage.svelte";

  let found = $state.raw<{ note: Note; opened?: Exclude<OpenedNote, { status: "notFound" }> }>();
  let error = $state.raw<CommandError>();
  let round = $state(0);
  async function ask(id: string) {
    // Left a moment ago and not stored yet: storage does not have its last words.
    const kept = takeLeft(id);
    if (kept) return { note: kept };
    const store = await openStore();
    const [page, opened] = await Promise.all([store.page(id), store.openNote(id)]);
    if (!page || opened.status === "notFound") throw { code: "notFound", message: "" };
    return { note: new Note(store, page), opened };
  }
  $effect(() => {
    const id = page.params.id ?? "";
    void round;
    let live = true;
    [found, error] = [undefined, undefined];
    ask(id).then((answer) => live && (found = answer), (reason) => live && (error = reason));
    return () => (live = false);
  });
</script>

{#if found}
  {#key found}<NotePage note={found.note} opened={found.opened} onreopen={() => round++} />{/key}
{:else if error}
  <div class="pad"><Failure {error} /></div>
{/if}
