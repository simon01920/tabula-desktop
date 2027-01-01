<script lang="ts">
  import { page } from "$app/state";
  import type { CommandError } from "../../../lib/bindings/CommandError";
  import { Note, putBack, takeLeft } from "../../../lib/editor/note.svelte";
  import type { OpenedNote } from "../../../lib/editor/store";
  import { appStore as store } from "../../../lib/editor/appStore";
  import Failure from "../../../lib/views/Failure.svelte";
  import NotePage from "../../../lib/views/NotePage.svelte";

  let found = $state.raw<{ note: Note; opened?: Exclude<OpenedNote, { status: "notFound" }> }>();
  let error = $state.raw<CommandError>();
  let round = $state(0);
  async function ask(id: string) {
    // Left a moment ago and not stored yet: storage does not have its last words.
    const kept = takeLeft(id);
    if (kept) return { note: kept };
    const page = await store.page(id);
    const opened = page && (await store.openNote(id));
    if (!opened || opened.status === "notFound") throw { code: "notFound", message: "" };
    return { note: new Note(store, page), opened };
  }
  $effect(() => {
    const id = page.params.id ?? "";
    void round;
    let live = true;
    [found, error] = [undefined, undefined];
    ask(id).then(
      (answer) => {
        if (live) found = answer;
        // Left before it was open: nobody will end its session.
        else if (answer.opened?.status === "editor") void store.closeNote(answer.opened.session).catch(() => {});
        else if (!answer.opened) putBack(answer.note);
      },
      (reason) => live && (error = reason),
    );
    return () => (live = false);
  });
</script>

<!-- A list of one: a page that goes still has its own note, while `found` is already another one or none. -->
{#each found ? [found] : [] as { note, opened } (note)}
  <NotePage {note} {opened} onreopen={() => round++} />
{/each}
{#if error}
  <div class="pad"><Failure {error} /></div>
{/if}
