<script lang="ts">
  import type { CommandError } from "../bindings/CommandError";
  import { errorKey } from "../i18n/core";
  import { langOf, t } from "../i18n/index.svelte";
  import Icon from "../ui/Icon.svelte";

  let { error }: { error: CommandError } = $props();
  const key = $derived(errorKey(error.code));
</script>

<!-- By code: the message the command sends is English only. -->
<p role="alert" lang={langOf(key)}><Icon name="warning" size={18} /><span>{t(key)}</span></p>

<style>
  p { display: flex; align-items: center; gap: 10px; background: var(--card); border-radius: 14px; box-shadow: 0 0 0 1px var(--line), var(--lift); padding: 12px 14px; margin: 0 0 14px; }
  p > :global(svg) { color: var(--red); }
</style>
