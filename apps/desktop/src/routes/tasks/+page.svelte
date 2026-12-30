<script lang="ts">
  import { page } from "$app/state";
  import Tasks from "../../lib/views/Tasks.svelte";
</script>

<!-- A link that asks for something ("Add homework", a task) starts the page anew. -->
{#key page.url.search}<Tasks />{/key}
