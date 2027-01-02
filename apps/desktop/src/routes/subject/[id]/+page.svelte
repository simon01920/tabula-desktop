<script lang="ts">
  import { page } from "$app/state";
  import { library } from "../../../lib/commands";
  import Failure from "../../../lib/views/Failure.svelte";
  import { load } from "../../../lib/views/load.svelte";
  import NotFound from "../../../lib/views/NotFound.svelte";
  import SubjectPage from "../../../lib/views/SubjectPage.svelte";

  const all = load(library, 60_000);
  const found = $derived(all.data?.subjects.find((item) => item.subject.id === page.params.id));
</script>

{#if found}
  {#key found.subject.id}<SubjectPage {found} />{/key}
{:else if all.error}
  <div class="pad"><Failure error={all.error} /></div>
{:else if all.data}
  <NotFound />
{/if}
