<script lang="ts">
  import { resolve } from "$app/paths";
  import { errorKey } from "../i18n/core";
  import { langOf, t } from "../i18n/index.svelte";
  import Button from "../ui/Button.svelte";
  import Character from "../ui/Character.svelte";
  import { states } from "../ui/characters";
  import { area } from "../ui/offers";
  import { newPageCommand } from "./menus";

  const key = errorKey("notFound");
</script>

<svelte:head><title>Tabula</title></svelte:head>

<!-- A page, subject or address that is not there (DESIGN_SYSTEM §7.1). -->
<div class="pad" {@attach area(() => [newPageCommand({})])}>
  <div class="missing">
    <Character {...states.pageMissing} />
    <h1 lang={langOf(key)}><span role="alert">{t(key)}</span></h1>
    <Button lang={langOf("nav.allNotes")} href={resolve("/notes")}>{t("nav.allNotes")}</Button>
  </div>
</div>

<style>
  .missing { display: grid; justify-items: center; gap: 10px; padding: 28px 16px; text-align: center; }
  h1 { font: inherit; color: var(--pencil); }
</style>
