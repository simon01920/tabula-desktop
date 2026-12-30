<script lang="ts">
  import type { CommandError } from "../bindings/CommandError";
  import { errorKey } from "../i18n/core";
  import { langOf, t } from "../i18n/index.svelte";

  let { error }: { error: CommandError } = $props();
  const key = $derived(errorKey(error.code));
</script>

<!-- By code: the message the command sends is English only. -->
<p role="alert" class="bad" lang={langOf(key)}>⚠ {t(key)}</p>
