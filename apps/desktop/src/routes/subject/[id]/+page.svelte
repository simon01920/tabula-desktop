<script lang="ts">
  import { page } from "$app/state";
  import { library } from "../../../lib/commands";
  import Failure from "../../../lib/views/Failure.svelte";
  import { load } from "../../../lib/views/load.svelte";
  import Soon from "../../../lib/views/Soon.svelte";

  const all = load(library, 60_000);
  const found = $derived(all.data?.subjects.find((item) => item.subject.id === page.params.id));
</script>

{#if found}
  <Soon title={found.subject.name} subject={found.subject} line={[found.teacher, found.room].filter(Boolean).join(", ")} text="soon.subject" about={found.subject.name} />
{:else if all.data || all.error}
  <div class="pad"><Failure error={all.error ?? { code: "notFound", message: "" }} /></div>
{/if}
