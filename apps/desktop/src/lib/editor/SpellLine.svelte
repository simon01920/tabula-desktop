<script lang="ts">
  import { resolve } from "$app/paths";
  import type { SpellState } from "../bindings/SpellState";
  import { spellStatus } from "../commands";
  import { isLocale, languages } from "../i18n/core";
  import { langOf, t } from "../i18n/index.svelte";
  import { remember, remembered } from "../shell/shell.svelte";
  import Button from "../ui/Button.svelte";
  import Icon from "../ui/Icon.svelte";
  import type { Note } from "./note.svelte.ts";

  /** Why nothing is marked in this note, under its text, so that the text does not move. Once dismissed it does not return for this language. */
  let { note, unspelt }: { note: Note; unspelt: { state: SpellState; language: string } } = $props();
  const fact = $derived(`${unspelt.state}:${unspelt.language}`);
  let quiet = $state.raw((remembered("spellQuiet") ?? "").split(" "));
  function dismiss() {
    quiet = [...quiet, fact];
    remember("spellQuiet", quiet.join(" "));
    note.editor?.commands.focus(undefined, { scrollIntoView: false });
  }
  /** Fetched in Settings, and then back to the note: nothing tells of its arrival. */
  let isComing = $state(false);
  /** As long as there is nowhere to fetch a dictionary from, no note says so: Settings does. */
  let isHosted = $state(false);
  $effect(() => {
    const { state, language } = unspelt;
    if (state !== "noPack" && state !== "notAvailable") return;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let isOver = false;
    const ask = async () => {
      const status = await spellStatus().catch(() => undefined);
      const pack = status?.packs.find((pack) => pack.language === language);
      if (isOver) return;
      isHosted = !!status?.isHosted;
      isComing = pack?.state === "downloading";
      if (isComing) timer = setTimeout(ask, 500);
      else if (timer) note.respell();
    };
    void ask();
    return () => {
      isOver = true;
      isComing = false;
      clearTimeout(timer);
    };
  });
  const key = $derived(isComing ? "spell.line.coming" : `spell.line.${unspelt.state}`);
  const name = $derived(isLocale(unspelt.language) ? languages[unspelt.language][0] : unspelt.language);
</script>

{#if !quiet.includes(fact) && (unspelt.state !== "notAvailable" || isHosted)}
  <div class="line" data-spell={unspelt.state}>
    <Icon name="info" size={15} />
    <span class="grow" lang={langOf(key)}>{t(key, name)} <a href={resolve("/settings/[[what]]", { what: "spelling" })} lang={langOf("spell.settings")}>{t("spell.settings")}</a></span>
    <Button kind="icon" icon="close" label={t("spell.dismiss")} lang={langOf("spell.dismiss")} onclick={dismiss} />
  </div>
{/if}

<style>
  .line { flex: none; display: flex; align-items: center; gap: 8px; padding: 3px 10px 3px 18px; border-top: 1px solid var(--line); font-size: 13px; color: var(--pencil); }
  a { color: var(--ink); text-decoration: underline; text-underline-offset: 3px; white-space: nowrap; margin-inline-start: 4px; }
</style>
