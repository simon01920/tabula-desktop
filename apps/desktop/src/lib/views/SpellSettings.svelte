<script lang="ts">
  import { resolve } from "$app/paths";
  import type { CommandError } from "../bindings/CommandError";
  import type { PackView } from "../bindings/PackView";
  import type { SpellStatus } from "../bindings/SpellStatus";
  import { dictionaryWords, openLink, removeDictionaryWord, spellCancel, spellInstall, spellRemove, spellStatus, spellTurn } from "../commands";
  import { isLocale, languages } from "../i18n/core";
  import { langOf, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import Card from "../ui/Card.svelte";
  import Icon from "../ui/Icon.svelte";
  import ProgressBar from "../ui/ProgressBar.svelte";
  import SectionLabel from "../ui/SectionLabel.svelte";
  import Switch from "../ui/Switch.svelte";
  import { size } from "../updates/words";
  import Failure from "./Failure.svelte";
  import { load } from "./load.svelte";
  import { rescueFocus } from "./nav";
  import { planner } from "./planner.svelte";

  let status = $state.raw<SpellStatus>();
  let error = $state.raw<CommandError>();
  /** For a screen reader: how a download ended. */
  let said = $state("");
  const nameOf = (code: string) => (isLocale(code) ? languages[code][0] : code);
  async function take(answer: Promise<SpellStatus>) {
    try {
      const next = await answer;
      const ended = next.packs.find((pack, at) => pack.state !== "downloading" && status?.packs[at]?.state === "downloading");
      if (ended) said = `${nameOf(ended.language)}: ${t(...lineOf(ended))}`;
      [status, error] = [next, undefined];
    } catch (reason) {
      error = reason as CommandError;
    }
  }
  void take(spellStatus());
  const isComing = $derived(!!status?.packs.some(({ state }) => state === "downloading"));
  $effect(() => {
    if (!isComing) return;
    const timer = setInterval(() => void take(spellStatus()), 500);
    return () => clearInterval(timer);
  });

  const offered = $derived(status?.packs.filter(({ state }) => state !== "notOffered") ?? []);
  const others = $derived(status?.packs.filter(({ state }) => state === "notOffered").map(({ language }) => nameOf(language)) ?? []);
  function lineOf(pack: PackView): [string, ...string[]] {
    const bytes = size(pack.bytes ?? 0);
    if (pack.state === "downloading") return ["spell.pack.downloading", size(pack.doneBytes ?? 0), bytes];
    if (pack.error) return [`spell.error.${pack.error}`];
    return [`spell.pack.${pack.state}`, bytes];
  }
  async function remove(language: string) {
    try {
      if (await spellRemove(language)) planner.toast = { text: t("spell.remove.left"), lang: langOf("spell.remove.left"), isProblem: true, isLong: true };
    } catch (reason) {
      planner.fail(reason as CommandError);
    }
    await take(spellStatus());
  }
  /** One button in each row that changes with the state: whoever has pressed it keeps the focus. */
  function doOf({ language, state, error, updateBytes }: PackView): { text: string; run: () => unknown } | undefined {
    if (state === "downloading") return { text: "edit.cancel", run: () => take(spellCancel(language)) };
    if (state === "ready" && !updateBytes) return { text: "spell.remove", run: () => remove(language) };
    if (!status?.isHosted) return;
    return { text: error || state === "damaged" ? "updates.do.tryAgain" : state === "ready" ? "spell.update" : "spell.download", run: () => take(spellInstall(language)) };
  }

  const own = load(dictionaryWords, 60_000);
  const groups = $derived([...new Set(own.data?.words.map(({ language }) => language))].map((language) => ({ language, words: own.data!.words.filter((word) => word.language === language) })));
  async function forget(id: string) {
    await planner.page(() => removeDictionaryWord(id));
    rescueFocus(() => null);
  }
</script>

<svelte:head><title>{t("spell.title")} – Tabula</title></svelte:head>

<div class="pad">
  <div class="settings">
    <a class="crumb" href={resolve("/settings/[[what]]", {})} lang={langOf("settings.title")}><Icon name="back" />{t("settings.title")}</a>
    <h1 lang={langOf("spell.title")}>{t("spell.title")}</h1>
    <p class="hidden" role="status">{said}</p>
    {#if error}<Failure {error} />{/if}
    {#if status}
      <Card>
        <div class="setting">
          <span class="grow"><b id="spelling" lang={langOf("spell.switch")}>{t("spell.switch")}</b><span class="q" id="spelling-text" lang={langOf("spell.switch.text")}>{t("spell.switch.text")}</span></span>
          <Switch isOn={status.isOn} labelledby="spelling" describedby="spelling-text" onclick={() => take(spellTurn(!status!.isOn))} />
        </div>
      </Card>

      <SectionLabel lang={langOf("spell.packs")}>{t("spell.packs")}</SectionLabel>
      <Card>
        {#if !status.isHosted}<div class="setting" data-unhosted><span class="grow q" lang={langOf("spell.unhosted")}>{t("spell.unhosted")}</span></div>{/if}
        {#each offered as pack (pack.language)}
          {const line = $derived(lineOf(pack))}
          {const act = $derived(doOf(pack))}
          <div class="setting" data-pack={pack.language} data-state={pack.state}>
            <span class="grow">
              <b id="pack-{pack.language}" lang={pack.language}>{nameOf(pack.language)}</b>
              <span class={["q num", { wrong: pack.state === "damaged" || (pack.error && pack.state !== "downloading") }]}><span lang={langOf(line[0])}>{t(...line)}</span></span>
              {#if pack.state === "downloading"}<span class="bar"><ProgressBar value={(pack.doneBytes ?? 0) / (pack.bytes || 1)} label={t(...line)} /></span>
              {:else if pack.source}<span class="q">{pack.licence}, <button type="button" class="source" onclick={() => openLink(pack.source!)} lang={langOf("spell.source")} aria-describedby="pack-{pack.language}">{t("spell.source")}</button></span>{/if}
            </span>
            {#if act}<Button lang={langOf(act.text)} aria-describedby="pack-{pack.language}" onclick={act.run}>{t(act.text, size(pack.bytes ?? 0))}</Button>{/if}
            {#if pack.state === "damaged" || (pack.state === "ready" && pack.updateBytes)}<Button kind="quiet" lang={langOf("spell.remove")} aria-describedby="pack-{pack.language}" onclick={() => remove(pack.language)}>{t("spell.remove")}</Button>{/if}
          </div>
        {/each}
        {#if status.isHosted && others.length}<div class="setting"><span class="grow q" lang={langOf("spell.others")}>{t("spell.others", others.join(", "))}</span></div>{/if}
      </Card>

      <SectionLabel lang={langOf("spell.own")}>{t("spell.own")}</SectionLabel>
      <Card>
        {#each groups as { language, words } (language)}
          <div class="setting own" data-own={language}>
            <span class="grow">
              <b lang={language}>{nameOf(language)}</b>
              <ul>{#each words as { id, word } (id)}<li><span lang={language}>{word}</span><Button kind="icon" icon="close" label={t("spell.own.remove", word)} lang={langOf("spell.own.remove")} onclick={() => forget(id)} /></li>{/each}</ul>
            </span>
          </div>
        {:else}<div class="setting"><span class="grow q" lang={langOf("spell.own.none")}>{t("spell.own.none")}</span></div>{/each}
      </Card>
    {/if}
  </div>
</div>

<style>
  .wrong { color: var(--red); }
  /* As high as the line that it stands in for. */
  .bar { display: block; max-width: 320px; padding: 8px 0 5px; }
  .source { font-size: 13px; color: var(--ink); text-decoration: underline; text-underline-offset: 3px; }
  ul { display: flex; flex-wrap: wrap; gap: 8px; margin: 10px 0 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 2px; padding-left: 12px; border-radius: 10px; background: var(--nested); overflow-wrap: anywhere; }
</style>
