<script lang="ts">
  import { page } from "$app/state";
  import { langOf, t } from "../../../lib/i18n/index.svelte";
  import type { IconName } from "../../../lib/ui/icons";
  import Soon from "../../../lib/views/Soon.svelte";

  const places: Record<string, [string, IconName, string]> = {
    years: ["nav.years.none", "clock", "soon.years"],
  };
  const [key, icon, text] = $derived(places[page.params.what ?? ""] ?? places.years);
</script>

<Soon title={t(key)} {icon} lang={langOf(key)} {text} />
