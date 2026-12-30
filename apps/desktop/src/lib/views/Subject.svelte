<script lang="ts">
  import type { SubjectView } from "../bindings/SubjectView";
  import SubjectTile from "../ui/SubjectTile.svelte";

  let { subject }: { subject: SubjectView } = $props();
</script>

<span class="subject"><SubjectTile {subject} /><span>{subject.name}</span></span>

<style>
  .subject { display: inline-flex; align-items: center; gap: 8px; min-width: 0; }
</style>
