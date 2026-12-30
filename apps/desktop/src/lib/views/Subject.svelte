<script lang="ts">
  import type { SubjectView } from "../bindings/SubjectView";
  import { shortCode, symbolOf, textOn } from "./logic";

  let { subject, name = true }: { subject: SubjectView; name?: boolean } = $props();
</script>

<span class="subject">
  <span class="swatch" style:background={subject.color} style:color={textOn(subject.color)} aria-hidden="true">
    {symbolOf(subject) || shortCode(subject)}
  </span>
  {#if name}<span>{subject.name}</span>{/if}
</span>
