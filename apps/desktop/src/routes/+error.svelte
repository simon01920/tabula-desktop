<script lang="ts">
  import { resolve } from "$app/paths";
  import { page } from "$app/state";
  import { langOf, t } from "../lib/i18n/index.svelte";
  import Button from "../lib/ui/Button.svelte";
  import NotFound from "../lib/views/NotFound.svelte";
</script>

{#if page.status === 404}
  <NotFound />
{:else}
  <div class="pad">
    <p role="alert">{page.status} {page.error?.message}</p>
    <Button lang={langOf("nav.allNotes")} href={resolve("/notes")}>{t("nav.allNotes")}</Button>
  </div>
{/if}
