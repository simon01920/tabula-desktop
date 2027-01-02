<script lang="ts">
  import { tick } from "svelte";
  import { addDictionaryWord, spellIgnore, spellSuggest } from "../commands";
  import { langOf, t } from "../i18n/index.svelte";
  import MenuItem from "../ui/MenuItem.svelte";
  import { planner } from "../views/planner.svelte";
  import { apply } from "./actions.ts";
  import type { Note } from "./note.svelte.ts";
  import { correct, type Word } from "./spell.ts";

  /** What a menu offers for a misspelt word, above its own rows. `act`: closes the menu, then does it. */
  let { note, word: given, act }: { note: Note; word: Word; act: (run: () => unknown) => void } = $props();
  // svelte-ignore state_referenced_locally (a menu belongs to one word)
  const [word, { languages }] = [given, note.speller!]; // gone from the menu when it is closed
  /** Nothing yet: it can take seconds, and the menu is there at once. */
  let found = $state.raw<string[]>();
  let rows: HTMLElement;
  void spellSuggest(languages, word.text).then(({ words }) => words, () => []).then(async (words) => {
    const isWaiting = !!rows?.querySelector("button:focus");
    const before = rows?.offsetHeight ?? 0;
    found = words;
    await tick();
    // The menu grows upwards, so that the rows below stay under the pointer (At).
    rows?.dispatchEvent(new CustomEvent("rise", { bubbles: true, detail: rows.offsetHeight - before }));
    if (isWaiting) rows?.querySelector("button")?.focus();
  });
  async function ignore() {
    await spellIgnore(word.text).catch(() => {});
    note.respell();
  }
  const wait = $derived(found ? "spell.none" : "spell.wait");
</script>

<div class="place" bind:this={rows}>
  {#each found ?? [] as better (better)}
    <MenuItem tip={better.length > 20 ? better : undefined} lang={languages.length === 1 ? languages[0] : undefined} onpick={() => act(() => apply(note.editor!, correct(word, better)))}><b>{better}</b></MenuItem>
  {:else}
    <MenuItem lang={langOf(wait)} reason={t(wait)} onpick={() => {}}>{t(wait)}</MenuItem>
  {/each}
</div>
<MenuItem icon="plus" lang={langOf("spell.add")} onpick={() => act(() => planner.page(() => addDictionaryWord(word.text, languages[0])))}>{t("spell.add")}</MenuItem>
<MenuItem icon="close" lang={langOf("spell.ignore")} onpick={() => act(ignore)}>{t("spell.ignore")}</MenuItem>

<style>
  b { display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>
