<script lang="ts">
  import { resolve } from "$app/paths";
  import { absences, appInfo } from "../commands";
  import { languages, type Locale } from "../i18n/core";
  import { getLocale, langOf, setLocale, t } from "../i18n/index.svelte";
  import type { Motion } from "../shell/entrance";
  import { getMotion, setMotion, systemAsksForLess } from "../shell/motion.svelte";
  import { remember, remembered } from "../shell/shell.svelte";
  import { getMaterial, getTheme, setMaterial, setTheme, type Material, type Theme } from "../shell/theme.svelte";
  import Card from "../ui/Card.svelte";
  import Icon from "../ui/Icon.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import Switch from "../ui/Switch.svelte";
  import { load } from "./load.svelte";
  import { trackAbsences } from "./planner.svelte";

  let onClick = $state(remembered("embedsOnClick") === "yes");
  function loadOnClick() {
    onClick = !onClick;
    remember("embedsOnClick", onClick ? "yes" : "no");
  }
  const absent = load(absences, 60_000);
  const info = load(appInfo, 3_600_000);
  const tracks = $derived(absent.data?.summary?.trackingEnabled);
  const named = <T extends string>(items: [T, string][]) => items.map(([value, key]) => ({ value, text: t(key), lang: langOf(key) }));
  const themes = $derived(named<Theme>([["system", "settings.theme.system"], ["light", "settings.theme.light"], ["dark", "settings.theme.dark"]]));
  const materials = $derived(named<Material>([["system", "settings.theme.system"], ["glass", "settings.transparency.glass"], ["solid", "settings.transparency.solid"]]));
  const motions = $derived(named<Motion>([["default", "settings.animations.default"], ["faster", "settings.animations.faster"], ["none", "settings.animations.none"]]));
</script>

<svelte:head><title>{t("settings.title")} – Tabula</title></svelte:head>

<div class="pad">
  <div class="settings">
    <h1 lang={langOf("settings.title")}>{t("settings.title")}</h1>
    <Card>
      <div class="setting"><b class="grow" lang={langOf("settings.theme")}>{t("settings.theme")}</b><Segmented label={t("settings.theme")} options={themes} value={getTheme()} onpick={setTheme} /></div>
      <div class="setting"><b class="grow" lang={langOf("settings.transparency")}>{t("settings.transparency")}</b><Segmented label={t("settings.transparency")} options={materials} value={getMaterial()} onpick={setMaterial} /></div>
      <div class="setting">
        <span class="grow"><b lang={langOf("settings.animations")}>{t("settings.animations")}</b><span id="animations-text"><span class="q" lang={langOf("settings.animations.text")}>{t("settings.animations.text")}</span>{#if systemAsksForLess()}<span class="q" lang={langOf("settings.animations.system")}>{t("settings.animations.system")}</span>{/if}</span></span>
        <Segmented label={t("settings.animations")} describedby="animations-text" options={motions} value={getMotion()} onpick={setMotion} />
      </div>
      <label class="setting">
        <b class="grow">{t("settings.language.title")}</b>
        <select value={getLocale()} onchange={(event) => setLocale(event.currentTarget.value as Locale)}>
          {#each Object.entries(languages) as [code, [name]] (code)}<option value={code} lang={code}>{name}</option>{/each}
        </select>
      </label>
      <div class="setting"><span class="grow"><b id="embeds" lang={langOf("settings.embeds")}>{t("settings.embeds")}</b><span class="q" lang={langOf("settings.embeds.text")}>{t("settings.embeds.text")}</span></span><Switch isOn={onClick} labelledby="embeds" onclick={loadOnClick} /></div>
      {#if tracks !== undefined}
        <div class="setting"><b class="grow" id="track" lang={langOf("absences.track")}>{t("absences.track")}</b><Switch isOn={tracks} labelledby="track" onclick={() => trackAbsences(!tracks)} /></div>
      {/if}
      <a class="setting" href={resolve("/settings/[[what]]", { what: "spelling" })}>
        <span class="grow"><b lang={langOf("spell.title")}>{t("spell.title")}</b><span class="q" lang={langOf("spell.about")}>{t("spell.about")}</span></span><Icon name="forward" />
      </a>
      <a class="setting" href={resolve("/settings/[[what]]", { what: "updates" })}>
        <span class="grow"><b lang={langOf("settings.updates")}>{t("settings.updates")}</b>{#if info.data}<span class="q num">Tabula {info.data.version}{info.data.profile === "debug" ? " debug" : ""}</span>{/if}</span><Icon name="forward" />
      </a>
    </Card>
  </div>
</div>

<style>
  select { height: 32px; max-width: 100%; padding: 0 10px; border-radius: 10px; border: 1px solid var(--edge); background: var(--card); }
</style>
