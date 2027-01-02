<script lang="ts">
  import { NodeSelection } from "@tiptap/pm/state";
  import { langOf, t } from "../i18n/index.svelte";
  import Icon from "../ui/Icon.svelte";
  import { shownText } from "./blocks/cue/cue.ts";
  import { addLine, apply, lifted, span, unitAt } from "./actions.ts";
  import { enter } from "./keys.ts";
  import type { Note } from "./note.svelte.ts";

  /**
   * "+" and six dots beside the block under the pointer, or the one with the caret. One pair for the whole note, moved about: a
   * pair in every block would weigh on long ones. It is out of the way while the student types.
   */
  let { note, host }: { note: Note; host: HTMLElement } = $props();
  type Place = { pos: number; top: number; bottom: number; line: number };
  let place = $state.raw<Place>();
  let isTyping = $state(false);
  const opened = $derived(note.ask?.kind === "block" ? note.ask.pos : undefined);

  function measure(pos: number): Place | undefined {
    const { view, state } = note.editor!;
    const unit = unitAt(state.doc, pos);
    const dom = unit && view.nodeDOM(unit.pos);
    if (!unit || !(dom instanceof HTMLElement)) return;
    const [box, zero] = [dom.getBoundingClientRect(), host.getBoundingClientRect().top];
    // Level with the first line; a card has none.
    let first = unit.node.isTextblock ? unit.pos + 1 : 0;
    if (!first) unit.node.descendants((node, pos) => ((first ||= node.isTextblock ? unit.pos + pos + 2 : 0), !first));
    const line = unit.node.isAtom || unit.node.type.name === "table" || !first ? { top: box.top, bottom: Math.min(box.bottom, box.top + 44) } : view.coordsAtPos(first);
    return { pos: unit.pos, top: box.top - zero, bottom: box.bottom - zero, line: (line.top + line.bottom) / 2 - zero };
  }
  let frame = 0;
  const later = (run: () => void) => {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(run);
  };
  function follow(event: PointerEvent) {
    isTyping = false;
    if (opened !== undefined || (event.target as Element).closest("[data-handle]")) return;
    later(() => {
      const { editor } = note;
      if (!editor || editor.isDestroyed) return;
      const box = editor.view.dom.getBoundingClientRect();
      const found = editor.view.posAtCoords({ left: Math.min(Math.max(event.clientX, box.left + 40), box.right - 20), top: event.clientY });
      place = found ? measure(found.inside >= 0 ? Math.max(found.inside, found.pos) : found.pos) : undefined;
    });
  }
  $effect(() => {
    const { editor } = note;
    if (!editor) return;
    // Typing hides it; a moved caret shows it again. Nothing is measured for a key.
    const onUpdate = () => {
      isTyping = true;
      place = undefined;
    };
    const onSelect = () => {
      if (!isTyping && editor.isFocused) later(() => !editor.isDestroyed && (place = measure(editor.state.selection.from)));
    };
    const onKey = (event: KeyboardEvent) => {
      if (/^(Arrow|Page|Home|End|F10)/.test(event.key)) isTyping = false;
    };
    host.addEventListener("pointermove", follow);
    editor.on("update", onUpdate).on("selectionUpdate", onSelect);
    editor.view.dom.addEventListener("keydown", onKey, true);
    return () => {
      cancelAnimationFrame(frame);
      host.removeEventListener("pointermove", follow);
      editor.off("update", onUpdate).off("selectionUpdate", onSelect);
      if (!editor.isDestroyed) editor.view.dom.removeEventListener("keydown", onKey, true);
    };
  });

  /** The block menu for the unit at `pos`; its end is where the menu hangs, as drawn. */
  export function open(pos: number) {
    const { editor } = note;
    if (!editor) return;
    const unit = unitAt(editor.state.doc, pos);
    if (!unit) return;
    enter(editor, unit.pos, unit.node);
    place = measure(unit.pos);
    if (!place) return;
    const box = host.getBoundingClientRect();
    note.ask = { kind: "block", pos: unit.pos, box: { left: box.left, right: box.right + 8, top: box.top + place.top, bottom: Math.min(box.top + place.bottom, box.top + place.top + 32) } };
  }
  function add() {
    const { editor } = note;
    if (!editor || !place) return;
    const unit = unitAt(editor.state.doc, place.pos);
    if (!unit) return;
    enter(editor, unit.pos, unit.node);
    if (unit.node.type.name !== "paragraph" || unit.node.content.size) apply(editor, addLine("below", unit.pos));
    editor.chain().focus().insertContent("/").run(); // opens the same list as typing it
  }
  let dragged = false;
  function lift(event: DragEvent) {
    const { editor } = note;
    if (!editor || !place || !event.dataTransfer) return;
    const { view } = editor;
    const unit = unitAt(view.state.doc, place.pos);
    const range = unit && span(view.state, unit.pos);
    if (!range) return;
    // What is dragged is what is selected: ProseMirror takes it away from there when it lands.
    const isOne = range.to - range.from === unit.node.nodeSize && NodeSelection.isSelectable(unit.node);
    if (isOne) view.dispatch(view.state.tr.setSelection(NodeSelection.create(view.state.doc, range.from)));
    event.dataTransfer.effectAllowed = "copyMove";
    event.dataTransfer.setData("text/plain", shownText(view.state, unit.pos));
    const dom = view.nodeDOM(range.from);
    if (dom instanceof HTMLElement) event.dataTransfer.setDragImage(dom, 0, 0);
    view.dragging = lifted(view.state, range);
    dragged = true;
  }
  function drop() {
    const { editor } = note;
    if (editor && dragged) editor.view.dragging = null;
    dragged = false;
    place = undefined;
  }
</script>

{#if opened !== undefined && place}<div class="chosen" style:top="{place.top}px" style:height="{place.bottom - place.top}px"></div>{/if}
{#if place && (!isTyping || opened !== undefined)}
  <div class="handle" data-handle style:top="{place.line - 13}px">
    <button type="button" tabindex="-1" aria-label={t("editor.handle.add")} data-tip={t("editor.handle.add")} lang={langOf("editor.handle.add")} onmousedown={(event) => event.preventDefault()} onclick={add}><Icon name="plus" /></button>
    <button type="button" tabindex="-1" draggable="true" aria-haspopup="menu" aria-expanded={opened !== undefined} aria-label={t("editor.handle.menu")} data-tip={t("editor.handle.menu")} lang={langOf("editor.handle.menu")} onclick={() => place && open(place.pos)} ondragstart={lift} ondragend={drop}><Icon name="handle" /></button>
  </div>
{/if}

<style>
  .handle { position: absolute; right: calc(100% + 8px); display: flex; color: var(--pencil); z-index: 2; }
  button { width: 24px; height: 26px; border-radius: 6px; display: grid; place-items: center; }
  button:hover, button[aria-expanded="true"] { background: var(--hover); }
  button[draggable] { cursor: grab; }
  .chosen { position: absolute; left: -8px; right: -8px; border-radius: 9px; background: var(--ink-soft); box-shadow: 0 0 0 1.5px var(--ink); pointer-events: none; }
  @media (max-width: 599px) { .handle { right: 100%; } button:first-child { display: none; } }
  @media (forced-colors: active) { .chosen { outline: 2px solid Highlight; } }
</style>
