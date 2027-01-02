<script lang="ts">
  import { page } from "$app/state";
  import SpellSettings from "../../../lib/views/SpellSettings.svelte";
  import Settings from "../../../lib/views/Settings.svelte";
  import Changes from "../../../lib/updates/Changes.svelte";
  import UpdateSettings from "../../../lib/updates/UpdateSettings.svelte";
</script>

{#if page.params.what === "updates"}<UpdateSettings />{:else if page.params.what === "changes"}<Changes />{:else if page.params.what === "spelling"}<SpellSettings />{:else}<Settings />{/if}
