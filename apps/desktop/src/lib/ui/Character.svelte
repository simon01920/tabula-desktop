<script lang="ts">
  import { asset } from "$app/paths";
  import { filesOf, loops, pictures, type Shown } from "./characters";

  /** `size` is the longer side, at most 160. Without a `label` it is decoration: the state's own text says what is so. */
  let { character, pose, size = 120, label = "", still = false }: Shown & { size?: number; label?: string; still?: boolean } = $props();
  const name = $derived(`${character}-${pose}` as keyof typeof pictures);
  const loop = $derived(still ? undefined : loops[name]);
  const files = $derived(still ? [name] : filesOf(name));
  const box = $derived(pictures[name].map((side) => Math.round((side / Math.max(...pictures[name])) * Math.min(size, 160))));
</script>

<!-- All drawings are in the page at once, so that no change blinks; static/launch.css shows them in turn. -->
<!-- `still`: the first drawing alone, and nothing moves. -->
<span class={["character", !still && [pose, loop ? `loop loop-${loop}` : "still"]]}>
  {#each files as file, i (file)}<img src={asset(`characters/${file}.webp` as Parameters<typeof asset>[0])} alt={i ? "" : label} width={box[0]} height={box[1]} draggable="false" decoding="sync" />{/each}
</span>

<style>
  /* Only transform here and opacity in the loops. With None the one rule of static/launch.css stops it all. */
  .character { display: grid; flex: none; }
  img { filter: var(--art-edge); }
  .still { animation: breathe 5s ease-in-out infinite; }
  .search { animation: look 3.2s ease-in-out infinite; }
  .asleep { transform-origin: bottom center; animation: sway 4s ease-in-out infinite; }
  /* With each fall of the confetti (the same 3 s as the drawings). */
  .joy { animation: hop 3s ease-out infinite; }
  @keyframes breathe { 50% { transform: translateY(-3px); } }
  @keyframes look { 50% { transform: translateY(-5px); } }
  @keyframes sway { 0%, 100% { transform: rotate(-3deg); } 50% { transform: rotate(3deg); } }
  @keyframes hop { 0%, 50%, 70%, 100% { transform: translateY(0); } 58% { transform: translateY(-10px); } 66% { transform: translateY(0); } 68% { transform: translateY(-3px); } }
</style>
