<script lang="ts">
  import { spellStatus } from "../commands";
  import { isLocale, languages } from "../i18n/core";
  import { getLocale, langOf, t } from "../i18n/index.svelte";
  import { load } from "../views/load.svelte";
  import type { Note } from "./note.svelte.ts";
  import { languagesOf } from "./spell.ts";

  /** What the note is written in, for spell-check and for screen readers: one language, and a second one for mixed notes (EDITOR §2.2). */
  let { note, locked }: { note: Note; locked?: string } = $props();
  const status = load(spellStatus, 60_000);
  const [first = "none", second = ""] = $derived(languagesOf(note.page, getLocale()));
  const codes = Object.keys(languages);
  /** One that a newer version has written stays as it is. */
  const own = $derived(first === "none" || isLocale(first) ? codes : [...codes, first]);
  function name(code: string) {
    const text = isLocale(code) ? languages[code][0] : code;
    const pack = status.data?.packs.find((pack) => pack.language === code);
    return !pack || pack.state === "ready" ? text : t("spell.language.lacks", text);
  }
  const choose = (first: string, second: string) => note.change({ spellLanguage: first, spellLanguage2: second && second !== first && first !== "none" ? second : null });
</script>

<div data-languages>
  <select aria-label={t("spell.language")} disabled={!!locked} value={first} onchange={(event) => choose(event.currentTarget.value, second)}>
    {#each own as code (code)}<option value={code} lang={code}>{name(code)}</option>{/each}
    <option value="none" lang={langOf("spell.language.none")}>{t("spell.language.none")}</option>
  </select>
  {#if isLocale(first)}
    <select aria-label={t("spell.language.second")} disabled={!!locked} value={second} onchange={(event) => choose(first, event.currentTarget.value)}>
      <option value="" lang={langOf("spell.language.noSecond")}>{t("spell.language.noSecond")}</option>
      {#each codes.filter((code) => code !== first) as code (code)}<option value={code} lang={code}>{name(code)}</option>{/each}
    </select>
  {/if}
</div>

<style>
  div { display: grid; gap: 8px; }
  select { height: 32px; width: 100%; padding: 0 10px; border-radius: 10px; border: 1px solid var(--edge); background: var(--card); text-overflow: ellipsis; }
</style>
