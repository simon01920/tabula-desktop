<script lang="ts">
  /** Something waits for the student. Never alone: the words stand beside it, or in the name of the button it sits on. */
  let { corner = false }: { corner?: boolean } = $props();
</script>

<i class={{ corner }} aria-hidden="true"></i>

<style>
  i { width: 7px; height: 7px; border-radius: 50%; background: var(--btn); flex: none; margin: 0 2px; }
  .corner { position: absolute; right: 4px; top: 4px; margin: 0; box-shadow: 0 0 0 2px var(--dotring); }
  @media (forced-colors: active) { i { background: Highlight; } }
</style>
