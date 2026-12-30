<script lang="ts">
  import { asset } from "$app/paths";

  /** The Tabula mark, at rest. Decorative unless it has a `label`. The moving one is the launch screen (app.html). */
  let { size = 96, label = "" }: { size?: number; label?: string } = $props();
</script>

<!-- The mark is not under the licence of the code: see "Brand" in NOTICE. -->
<img src={asset("favicon.svg")} width={size} height={size} alt={label} draggable="false" />
