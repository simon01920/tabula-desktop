<script lang="ts">
  import { page } from "$app/state";
  import { langOf, t } from "../../../lib/i18n/index.svelte";
  import type { IconName } from "../../../lib/ui/icons";
  import Soon from "../../../lib/views/Soon.svelte";

  const places: Record<string, [string, IconName, string]> = {
    notes: ["nav.allNotes", "notes", "soon.notes"],
    new: ["nav.newPage", "newPage", "soon.new"],
    starred: ["nav.starred", "star", "soon.starred"],
    years: ["nav.years.none", "clock", "soon.years"],
    search: ["nav.search", "search", "soon.search"],
    trash: ["nav.trash", "trash", "soon.trash"],
    homework: ["today.addHomework", "tasks", "soon.editing"],
  };
  const [key, icon, text] = $derived(places[page.params.what ?? ""] ?? places.notes);
</script>

<Soon title={t(key)} {icon} lang={langOf(key)} {text} />
