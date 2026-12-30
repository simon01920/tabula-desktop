<script lang="ts">
  import { absences, appInfo } from "../commands";
  import { languages, type Locale } from "../i18n/core";
  import { getLocale, langOf, setLocale, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import Popover from "../ui/Popover.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import Checkbox from "../ui/Checkbox.svelte";
  import { load } from "../views/load.svelte";
  import { trackAbsences } from "../views/planner.svelte";
  import { getMaterial, getTheme, setMaterial, setTheme, type Material, type Theme } from "./theme.svelte";

  const absent = load(absences, 60_000);
  const info = load(appInfo, 3_600_000);
  const named = <T extends string>(items: [T, string][]) => items.map(([value, key]) => ({ value, text: t(key), lang: langOf(key) }));
  const themes = $derived(named<Theme>([["system", "settings.theme.system"], ["light", "settings.theme.light"], ["dark", "settings.theme.dark"]]));
  const materials = $derived(
    named<Material>([["system", "settings.theme.system"], ["glass", "settings.transparency.glass"], ["solid", "settings.transparency.solid"]]),
  );
</script>

<Popover label={t("settings.title")} at="above" width={312}>
  {#snippet trigger(attributes)}
    <Button kind="icon" icon="settings" label={t("settings.title")} lang={langOf("settings.title")} id="settings" aria-keyshortcuts="Control+," {...attributes} />
  {/snippet}
  <div class="body">
    <h2 lang={langOf("settings.title")}>{t("settings.title")}</h2>
    <div class="field"><span lang={langOf("settings.theme")}>{t("settings.theme")}</span><Segmented label={t("settings.theme")} options={themes} value={getTheme()} onpick={setTheme} /></div>
    <div class="field"><span lang={langOf("settings.transparency")}>{t("settings.transparency")}</span><Segmented label={t("settings.transparency")} options={materials} value={getMaterial()} onpick={setMaterial} /></div>
    <label class="field">
      <span>{t("settings.language.title")}</span>
      <select value={getLocale()} onchange={(event) => setLocale(event.currentTarget.value as Locale)}>
        {#each Object.entries(languages) as [code, [name]] (code)}<option value={code} lang={code}>{name}</option>{/each}
      </select>
    </label>
    {#if absent.data?.summary}
      <label class="track"><Checkbox square label={t("absences.track")} checked={absent.data.summary.trackingEnabled} onchange={(event) => trackAbsences(event.currentTarget.checked)} /><span lang={langOf("absences.track")}>{t("absences.track")}</span></label>
    {/if}
    {#if info.data}<small class="q num">Tabula {info.data.version}{info.data.profile === "debug" ? " debug" : ""}</small>{/if}
  </div>
</Popover>

<style>
  .body { padding: 6px 8px 8px; display: grid; gap: 14px; }
  h2 { font-size: 15px; }
  .field { display: grid; justify-items: start; gap: 6px; font-weight: 500; }
  select { height: 36px; width: 100%; padding: 0 10px; border-radius: 10px; border: 1px solid var(--edge); background: var(--card); font-weight: 400; }
  .track { display: flex; align-items: center; gap: 10px; font-weight: 500; }
  small { font-size: 12px; }
</style>
