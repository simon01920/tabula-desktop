<script lang="ts">
  import { t } from "../../../i18n/index.svelte";
  import { snap, SNAPS } from "./logic.ts";
  import { glide } from "./stage.ts";

  /**
   * The width handles on the side that is free, with the guides and the number while one is dragged. `frame` is what is resized;
   * its parent is the room it has. Written once: when the pointer or the key is released.
   */
  let { frame, align, width, isFocusable, onpreview, onsize }: { frame: HTMLElement; align: string; width: number | null; isFocusable: boolean; onpreview: (percent: number | null) => void; onsize: (percent: number) => void } = $props();
  let percent = $state<number>();
  let isDragging = $state(false);
  /** `off`: how far from the edge the handle was taken, so that the picture does not jump to the pointer. */
  let from: { left: number; right: number; column: number; off: number };
  let measured = $state(100);

  const now = () => percent ?? width ?? Math.round((frame.offsetWidth / (frame.parentElement!.clientWidth || 1)) * 100);
  function preview(next: number) {
    percent = next;
    onpreview(next);
  }
  function done() {
    isDragging = false;
    if (percent === undefined) return;
    onsize(percent);
    percent = undefined;
    onpreview(null);
  }
  function onpointerdown(event: PointerEvent) {
    event.preventDefault();
    const { left, right } = frame.getBoundingClientRect();
    const edge = (event.currentTarget as HTMLElement).classList.contains("left") ? left : right;
    from = { left, right, column: frame.parentElement!.clientWidth, off: event.clientX - edge };
    isDragging = true;
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
  }
  function onpointermove(event: PointerEvent, side: "left" | "right") {
    if (!isDragging) return;
    const x = event.clientX - from.off;
    const wide = align === "center" ? 2 * Math.abs(x - (from.left + from.right) / 2) : side === "right" ? x - from.left : from.right - x;
    const next = snap((wide / from.column) * 100);
    // The catch at a quarter closes the last pixels.
    if (SNAPS.includes(next) && next !== percent) glide(frame, () => preview(next), 80, "linear");
    else preview(next);
  }
  function onkeydown(event: KeyboardEvent, side: "left" | "right") {
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    event.preventDefault();
    const outward = (event.key === "ArrowRight") === (side === "right");
    preview(Math.min(100, Math.max(10, now() + (outward ? 1 : -1) * (event.shiftKey ? 10 : 1))));
  }
  const sides = $derived(align === "center" ? (["left", "right"] as const) : ([align === "right" ? "left" : "right"] as const));
  /** Where the edge of a width would stand, seen from the frame, which has the dragged width itself. */
  function guide(mark: number) {
    const room = frame.parentElement!.clientWidth;
    const own = (room * (percent ?? 100)) / 100;
    if (align === "center") return ((50 + mark / 2) * room) / 100 - (room - own) / 2;
    return align === "right" ? ((100 - mark) * room) / 100 - (room - own) : (mark * room) / 100;
  }
</script>

{#if isDragging}
  <div class="guides" aria-hidden="true">
    {#each SNAPS as mark (mark)}<i class={{ on: percent === mark }} style:left="{guide(mark)}px"><b>{mark}</b></i>{/each}
  </div>
{/if}
{#each sides as side (side)}
  <button type="button" class={["grip", side, { on: isDragging }]} data-ctl tabindex={isFocusable ? 0 : -1} role="slider" aria-label={t("media.width")} aria-valuemin="10" aria-valuemax="100" aria-valuenow={percent ?? width ?? measured} aria-valuetext="{percent ?? width ?? measured} %"
    onfocus={() => (measured = now())} {onpointerdown} onpointermove={(event) => onpointermove(event, side)} onpointerup={done} onpointercancel={done}
    onkeydown={(event) => onkeydown(event, side)} onkeyup={(event) => /^Arrow/.test(event.key) && done()} onblur={done}><i></i></button>
{/each}
{#if percent !== undefined}<span class="number" aria-hidden="true">{percent} %</span>{/if}
