<script lang="ts">
  import type { Snippet } from "svelte";
  import { getLocale } from "../lib/i18n/index.svelte";
  import Frame from "../lib/shell/Frame.svelte";

  let { children }: { children: Snippet } = $props();
  document.documentElement.lang = getLocale();
</script>

<Frame>{@render children()}</Frame>
