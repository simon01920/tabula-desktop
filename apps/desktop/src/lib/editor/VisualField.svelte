<script lang="ts">
  import type { MathfieldElement } from "mathlive";
  import { motionNow } from "../shell/motion.svelte";
  import type { Piece } from "./formula-input.ts";
  import { createField, endNumber, insert, isIdleSpace, paste, pieceAt, placeAt, put, reachesOut, read, show, toNextPlace } from "./formula-visual.ts";

  /** The formula as it will look, edited in place (EDITOR §2.6). `onrefuse`: this formula cannot be edited here without losing something. */
  let { latex, label, lang, language, isUpright, onchange, onpiece, onblock, onrefuse }: {
    /** Read once, when the field opens. */
    latex: string;
    label: string;
    lang?: string;
    /** Of the note: it decides what the decimal sign is. */
    language: string;
    /** Letters are written upright, as in chemistry. */
    isUpright: boolean;
    onchange: (latex: string) => void;
    /** The name of the piece that the caret is in now. */
    onpiece: (name: string | undefined) => void;
    /** Something was not pasted; the key of the text that says why. */
    onblock: (why: string) => void;
    onrefuse: () => void;
  } = $props();
  let field = $state.raw<MathfieldElement>();
  let box = $state<HTMLElement>();
  /** The place that is being edited, as it lies in the box. */
  let place = $state<{ left: number; top: number; width: number; height: number; isEmpty: boolean }>();

  /** MathLive's own `focus()` waits for a timer; keys typed until then would be lost. */
  const focus = () => field && HTMLElement.prototype.focus.call(field);
  const open = (holder: HTMLElement) => {
    let isOver = false;
    createField(holder, label, language).then((made) => {
      if (isOver) return;
      if (!show(made, latex)) return onrefuse();
      made.onInsertStyle = () => (isUpright ? { variantStyle: "up" } : {});
      made.addEventListener("input", () => reachesOut(made) || onchange(read(made)));
      for (const event of ["input", "selection-change"]) made.addEventListener(event, mark);
      // The arrows stop at the ends of the formula; only Tab leaves it.
      made.addEventListener("move-out", (event) => event.preventDefault());
      const hadFocus = document.activeElement === box;
      field = made;
      if (hadFocus) focus();
      mark();
    }).catch((error: unknown) => {
      console.error(error);
      if (!isOver) onrefuse();
    });
    return () => void (isOver = true);
  };
  /** After the field has drawn itself, which it does with the next frame. */
  const mark = () => requestAnimationFrame(() => requestAnimationFrame(measure));
  function measure() {
    if (!field?.isConnected || !box) return;
    const holder = field.parentElement!;
    if (holder.scrollHeight > holder.clientHeight) field.shadowRoot!.querySelector(".ML__caret")?.scrollIntoView({ block: "nearest" });
    onpiece(pieceAt(field));
    const at = placeAt(field);
    const isEmpty = at?.start === at?.end;
    const parts = !at ? [] : isEmpty ? [field.shadowRoot!.querySelector(".ML__caret")?.getBoundingClientRect()] : Array.from({ length: at.end - at.start }, (_, i) => field!.getElementInfo(at.start + 1 + i)?.bounds);
    const seen = parts.filter((part) => !!part);
    // A place with a dashed box of its own is tinted by that box.
    if (!at || !seen.length || at.isBlank) return void (place = undefined);
    const { left, top } = box.getBoundingClientRect();
    const [from, to, above, below] = [Math.min(...seen.map((r) => r.left)), Math.max(...seen.map((r) => r.right)), Math.min(...seen.map((r) => r.top)), Math.max(...seen.map((r) => r.bottom))];
    place = { left: from - left - box.clientLeft - 3, top: above - top - box.clientTop - 2, width: to - from + 6, height: below - above + 4, isEmpty };
  }

  function change(act: (to: MathfieldElement) => void) {
    if (!field) return;
    act(field);
    focus();
  }
  export const insertPiece = (piece: Piece) => change((to) => insert(to, piece));
  export const insertSymbol = (tex: string) => change((to) => put(to, tex));

  /** Upright letters from now on, or the letters that are chosen. */
  export const write = (upright: boolean) => change((to) => to.selectionIsCollapsed || placeAt(to)?.isBlank || to.applyStyle({ variantStyle: upright ? "up" : "" }));

  /** Before MathLive sees the key. */
  function onkeydowncapture(event: KeyboardEvent) {
    if (!field || event.isComposing) return;
    const [isCommand, key] = [(event.ctrlKey || event.metaKey) && !event.altKey, event.key.toLowerCase()];
    if (event.key.length === 1 && !isCommand && !/\d/.test(event.key)) endNumber(field);
    if (event.key === " " && !isCommand && isIdleSpace(field)) event.preventDefault();
    else if (event.key === "Tab" && !isCommand && !event.altKey) {
      // Not handled: the browser goes on to the next control. MathLive has no binding for it.
      if (toNextPlace(field, event.shiftKey)) event.preventDefault();
    } else if (isCommand && (key === "z" || key === "y")) {
      event.preventDefault();
      field.executeCommand(key === "y" || event.shiftKey ? "redo" : "undo");
      if (reachesOut(field)) field.executeCommand("undo"); // what was not pasted does not come back by redo
    } else if ((event.key === "Backspace" || event.key === "Delete") && !isCommand && field.selectionIsCollapsed) {
      // The last character of a place leaves the dashed box behind.
      const at = placeAt(field);
      if (!at || at.isBlank || at.end !== at.start + 1 || field.position !== (event.key === "Backspace" ? at.end : at.start)) return;
      event.preventDefault();
      field.selection = { ranges: [[at.start, at.end]], direction: "none" };
      field.insert("#?", { selectionMode: "placeholder" });
    } else return;
    event.stopPropagation();
  }
  function onpastecapture(event: ClipboardEvent) {
    event.preventDefault();
    event.stopPropagation();
    const text = event.clipboardData?.getData("application/x-latex") || event.clipboardData?.getData("text/plain");
    if (!field || !text) return;
    const why = paste(field, text);
    onchange(read(field));
    if (why) onblock(why);
  }
  const look = $derived(motionNow() === "none" ? "none" : undefined);
</script>

<svelte:window onresize={mark} />
<!-- It holds the focus until the field is there. -->
<div class="visual" bind:this={box} data-first={field ? undefined : ""} tabindex="-1" {lang} style:--caret-blink={look} {onkeydowncapture} {onpastecapture}>
  {#if place}<div class={["place", { empty: place.isEmpty }]} style:left="{place.left}px" style:top="{place.top}px" style:width="{place.width}px" style:height="{place.height}px"></div>{/if}
  <div class="holder" onscroll={measure} {@attach open}></div>
</div>

<style>
  .visual { position: relative; overflow: hidden; min-width: 0; border: 1.5px solid var(--edge); border-radius: 10px; background: var(--card); outline: 0; }
  .visual:focus-within { border-color: var(--btn); }
  .holder { position: relative; display: grid; grid-template-columns: minmax(0, 1fr); min-height: 84px; max-height: 40vh; overflow: hidden auto; }
  .holder :global(math-field) {
    display: grid; grid-template-columns: minmax(0, 1fr); align-items: center; min-width: 0; contain: layout paint; /* nothing in a formula paints outside */ padding: 8px; border: 0; outline: 0; background: transparent; color: var(--text); font-size: 26px;
    --caret-color: var(--btn); --selection-color: var(--text); --selection-background-color: var(--ink-soft); --smart-fence-color: currentColor;
    --contains-highlight-color: currentColor; --contains-highlight-background-color: transparent;
  }
  .holder :global(math-field::part(virtual-keyboard-toggle)), .holder :global(math-field::part(menu-toggle)) { display: none; }
  .place { position: absolute; border-radius: 4px; background: var(--ink-soft); pointer-events: none; }
  .empty { min-width: 20px; margin-left: -7px; outline: 1.5px dashed var(--btn); outline-offset: -1.5px; }
</style>
