<script lang="ts">
  import Icon from "../../../ui/Icon.svelte";
  import { endingOf, iconOf, kindOfFile } from "./logic.ts";

  /** The sheet of paper with a folded corner. `isKept`: only a place, while copying or waiting. The name beside it says it all. */
  let { name, isKept = false }: { name: string; isKept?: boolean } = $props();
</script>

<span class={["sheet", { kept: isKept }]} aria-hidden="true"><Icon name={iconOf[kindOfFile(name)]} size={17} /><b>{endingOf(name)}</b></span>
