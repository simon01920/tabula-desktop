<script lang="ts">
  import { yUndoPluginKey } from "@tiptap/y-tiptap";
  import { CellSelection } from "@tiptap/pm/tables";
  import { TextSelection } from "@tiptap/pm/state";
  import { langOf, t } from "../../i18n/index.svelte";
  import Icon from "../../ui/Icon.svelte";
  import type { Box, Note } from "../note.svelte.ts";
  import { columnWidths, drawnBy } from "./extension.ts";
  import { isCrossed, NARROWEST, placeOf, selectLines, setWidths, WIDEST, type Axis, type Lines } from "./grid.ts";

  /**
   * The grips of the row and the column under the pointer, or of the cell with the caret, and the edge between two columns. One set for
   * the whole note, as the block handle. Out of the way while the student types.
   */
  let { note, host }: { note: Note; host: HTMLElement } = $props();
  type Spot = { cell: number; /** Where the first row ends. */ head: number; table: number; rows: Lines; columns: Lines; row: Box; column: Box; /** The column whose end is the edge. */ edge: number; x: number };
  let spot = $state.raw<Spot>();
  let isTyping = $state(false);
  let widths = $state.raw<number[]>();
  let edge = $state<HTMLElement>();
  const ask = $derived(note.ask?.kind === "table" ? note.ask : undefined);
  const isHeld = $derived(!!ask || !!widths);

  function measure(cell: number, x?: number): Spot | undefined {
    const { view, state } = note.editor!;
    const dom = view.nodeDOM(cell);
    const wrapper = dom instanceof HTMLElement ? dom.closest(".tableWrapper") : null;
    const place = placeOf({ doc: state.doc, selection: CellSelection.create(state.doc, cell) });
    if (!wrapper || !place || !(dom instanceof HTMLElement)) return;
    const { top, bottom, left, right } = place.rect;
    const [zero, box, all] = [host.getBoundingClientRect(), dom.getBoundingClientRect(), wrapper.getBoundingClientRect()];
    const lines = wrapper.querySelectorAll(":scope > table > tbody > tr");
    const from = lines[top].getBoundingClientRect().top;
    const to = lines[bottom - 1].getBoundingClientRect().bottom;
    // What is scrolled out of the table's own box has no grip.
    const [start, end] = [Math.max(box.left, all.left), Math.min(box.right, all.right)];
    const isStart = x !== undefined && left > 0 && x - box.left < box.right - x && x - box.left < 24;
    const at = isStart ? box.left : box.right;
    return {
      cell,
      head: lines[0].getBoundingClientRect().bottom - zero.top,
      table: place.start - 1,
      rows: { from: top, to: bottom },
      columns: { from: left, to: right },
      row: { left: all.left - zero.left, right: all.right - zero.left, top: from - zero.top, bottom: to - zero.top },
      column: { left: start - zero.left, right: end - zero.left, top: all.top - zero.top, bottom: all.bottom - zero.top },
      edge: (isStart ? left : right) - 1,
      x: at > all.right + 1 || at < all.left - 1 || start >= end ? NaN : at - zero.left,
    };
  }
  const caret = () => {
    const { editor } = note;
    if (!editor?.isFocused || isTyping) return;
    const place = placeOf(editor.state);
    const { selection } = editor.state;
    if (!place) return;
    for (let depth = selection.$head.depth; depth > 0; depth--) if (/^table(Cell|Header)$/.test(selection.$head.node(depth).type.name)) return measure(selection.$head.before(depth));
    return selection instanceof CellSelection ? measure(selection.$headCell.pos) : undefined;
  };
  let frame = 0;
  const later = (run: () => void) => {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(() => !isHeld && note.editor && !note.editor.isDestroyed && run());
  };
  function follow(event: PointerEvent) {
    const target = event.target as Element;
    if (isHeld || event.buttons || target.closest("[data-grip]")) return;
    isTyping = false;
    const { clientX } = event;
    later(() => {
      const cell = target.closest("td, th");
      const { view } = note.editor!;
      spot = cell && view.dom.contains(cell) ? measure(view.posAtDOM(cell, 0) - 1, clientX) : caret();
    });
  }
  $effect(() => {
    const { editor } = note;
    if (!editor) return;
    const onUpdate = () => {
      if (edge && document.activeElement === edge) return; // its own change
      isTyping = true;
      if (!isHeld) spot = undefined;
    };
    const onSelect = () => !isTyping && later(() => (spot = caret()));
    const onKey = (event: KeyboardEvent) => void (/^(Arrow|Page|Home|End|Tab|F10|Escape)/.test(event.key) && (isTyping = false));
    const onScroll = () => spot && later(() => (spot = measure(spot!.cell)));
    host.addEventListener("pointermove", follow);
    host.addEventListener("scroll", onScroll, true);
    editor.on("update", onUpdate).on("selectionUpdate", onSelect);
    editor.view.dom.addEventListener("keydown", onKey, true);
    return () => {
      cancelAnimationFrame(frame);
      host.removeEventListener("pointermove", follow);
      host.removeEventListener("scroll", onScroll, true);
      editor.off("update", onUpdate).off("selectionUpdate", onSelect);
      if (!editor.isDestroyed) editor.view.dom.removeEventListener("keydown", onKey, true);
    };
  });

  const inWindow = ({ left, right, top, bottom }: Box): Box => {
    const zero = host.getBoundingClientRect();
    return { left: left + zero.left, right: right + zero.left, top: top + zero.top, bottom: bottom + zero.top };
  };
  /** A command is about the table with the caret. */
  function enter(cell: number) {
    const { editor } = note;
    if (!editor || placeOf(editor.state)?.start === spot!.table + 1) return;
    editor.view.dispatch(editor.state.tr.setSelection(TextSelection.near(editor.state.doc.resolve(cell + 1))).setMeta("addToHistory", false));
  }
  function grip(axis: Axis) {
    const { editor } = note;
    if (!editor || !spot) return;
    enter(spot.cell);
    let lines = axis === "row" ? spot.rows : spot.columns;
    const { selection } = editor.state;
    const place = placeOf(editor.state)!;
    const marked: Lines = axis === "row" ? { from: place.rect.top, to: place.rect.bottom } : { from: place.rect.left, to: place.rect.right };
    // Several whole rows are selected and this is one of them: it is about all.
    const isOneOf = selection instanceof CellSelection && (axis === "row" ? selection.isRowSelection() : selection.isColSelection()) && marked.from <= lines.from && marked.to >= lines.to;
    if (isOneOf) lines = marked;
    else if (!isCrossed(place.table, axis, lines)) {
      // Not `apply`: that gives the focus to the text a moment later, and it belongs to the menu.
      const { tr } = editor.state;
      if (selectLines(axis, lines)(editor.state, tr)) editor.view.dispatch(tr);
    }
    const { row, column } = spot;
    note.ask = { kind: "table", axis, lines, box: inWindow(axis === "row" ? { ...row, left: row.left - 12 } : { ...column, bottom: spot.head }) };
  }
  /** The menu for the cells at `pos`, or those that are selected. False: there is no table. */
  export function open(pos?: number): boolean {
    const { editor } = note;
    if (!editor) return false;
    const { state, view } = editor;
    const { selection } = state;
    const isIn = pos === undefined || selection.ranges.some(({ $from, $to }) => $from.pos <= pos && $to.pos >= pos);
    if (!placeOf(isIn ? state : { doc: state.doc, selection: TextSelection.near(state.doc.resolve(pos)) })) return false;
    if (!isIn) view.dispatch(state.tr.setSelection(TextSelection.near(state.doc.resolve(pos))));
    const dom = view.nodeDOM(cellOf());
    const box = dom instanceof HTMLElement ? dom.getBoundingClientRect() : view.coordsAtPos(editor.state.selection.head);
    isTyping = false;
    note.ask = { kind: "table", axis: "cells", lines: { from: 0, to: 0 }, box: { left: box.left, right: box.right, top: box.top, bottom: Math.min(box.bottom, box.top + 60) } };
    return true;
  }
  function cellOf() {
    const { selection } = note.editor!.state;
    if (selection instanceof CellSelection) return selection.$headCell.pos;
    let depth = selection.$head.depth;
    while (!/^table(Cell|Header)$/.test(selection.$head.node(depth).type.name)) depth--;
    return selection.$head.before(depth);
  }
  /** From the menu: the edge of this column takes the keys. */
  export function resize(column: number) {
    spot = measure(cellOf());
    if (!spot) return;
    const { view } = note.editor!;
    const dom = view.nodeDOM(spot.table) as HTMLElement;
    const all = columnWidths(view, spot.table);
    const table = dom.querySelector("table")!.getBoundingClientRect();
    spot = { ...spot, edge: column, x: table.left + 1 + all.slice(0, column + 1).reduce((sum, width) => sum + width, 0) - host.getBoundingClientRect().left };
    requestAnimationFrame(() => edge?.focus());
  }

  // Dragging an edge trades width with the column behind it; only the last edge makes the table wider (EDITOR §5.2).
  let from: { widths: number[]; x: number; clientX: number } | undefined;
  function start(clientX: number) {
    if (!spot) return;
    from = { widths: columnWidths(note.editor!.view, spot.table), x: spot.x, clientX };
    widths = from.widths;
  }
  function shift(by: number) {
    if (!from || !spot) return;
    const { edge } = spot;
    const [own, next] = [from.widths[edge], from.widths[edge + 1]];
    const isLast = next === undefined;
    const step = Math.round(Math.max(NARROWEST - own, Math.min(by, isLast ? WIDEST - own : Math.max(0, next - NARROWEST))));
    widths = from.widths.map((width, index) => (index === edge ? width + step : index === edge + 1 ? width - step : width));
    const drawn = drawnBy(note.editor!.view, spot.table);
    drawn?.show(widths);
    // Lines wrap, so the table grows and shrinks under the pointer.
    spot = { ...spot, x: from.x + step, column: { ...spot.column, bottom: spot.column.top + (drawn?.dom.offsetHeight ?? 0) } };
  }
  function finish(isKept: boolean) {
    const { editor } = note;
    const [before, now] = [from, widths];
    [from, widths] = [undefined, undefined];
    if (!editor || !spot || !before || !now) return;
    const isMoved = now.some((width, index) => width !== before.widths[index]);
    if (!isKept || !isMoved) return void drawnBy(editor.view, spot.table)?.show();
    enter(spot.cell);
    // Not `apply`: that takes the focus into the text, and the next key belongs to the edge.
    const manager = yUndoPluginKey.getState(editor.state)?.undoManager;
    const { tr } = editor.state;
    const here = spot;
    manager?.stopCapturing();
    if (setWidths(now)(editor.state, tr)) editor.view.dispatch(tr);
    manager?.stopCapturing();
    // The change is no typing: the edge stays under the pointer. Lines may have become higher.
    isTyping = false;
    spot = here;
    later(() => (spot = { ...(measure(here.cell) ?? here), edge: here.edge, x: here.x }));
  }
  function press(event: PointerEvent) {
    if (event.button) return;
    event.preventDefault();
    edge!.setPointerCapture(event.pointerId);
    start(event.clientX);
  }
  function onkeydown(event: KeyboardEvent) {
    const way = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    if (way) {
      if (!from) start(0);
      const moved = widths![spot!.edge] - from!.widths[spot!.edge];
      shift(moved + way * (event.shiftKey ? 50 : 10));
    } else if (/^(Escape|Enter|Tab)$/.test(event.key)) {
      finish(event.key !== "Escape");
      note.editor?.commands.focus(undefined, { scrollIntoView: false });
    } else return;
    event.preventDefault();
    event.stopPropagation();
  }
  const isMarked = $derived(!!ask && ask.axis !== "cells" && !(note.read(({ state }) => state.selection instanceof CellSelection) ?? false));
</script>

{#if spot && (!isTyping || isHeld)}
  {#if isMarked}{const mark = $derived(ask!.axis === "row" ? spot.row : spot.column)}<div class="chosen" style:left="{mark.left}px" style:width="{mark.right - mark.left}px" style:top="{mark.top}px" style:height="{mark.bottom - mark.top}px"></div>{/if}
  <button type="button" class="row" data-grip tabindex="-1" aria-haspopup="menu" aria-expanded={ask?.axis === "row"} aria-label={t("editor.table.row", spot.rows.from + 1)} lang={langOf("editor.table.row")} style:left="{spot.row.left - 9}px" style:top="{(spot.row.top + spot.row.bottom) / 2 - 13}px" onmousedown={(event) => event.preventDefault()} onclick={() => grip("row")}><Icon name="handle" size={14} /></button>
  {#if spot.column.right - spot.column.left > 26}
    <button type="button" class="column" data-grip tabindex="-1" aria-haspopup="menu" aria-expanded={ask?.axis === "column"} aria-label={t("editor.table.column", spot.columns.from + 1)} lang={langOf("editor.table.column")} style:left="{(spot.column.left + spot.column.right) / 2 - 13}px" style:top="{spot.column.top - 9}px" onmousedown={(event) => event.preventDefault()} onclick={() => grip("column")}><Icon name="handle" size={14} /></button>
  {/if}
  {#if !Number.isNaN(spot.x)}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions (a separator that can be moved is a control) -->
    <div bind:this={edge} class={["edge", { held: !!widths }]} data-grip role="separator" aria-orientation="vertical" tabindex="-1" aria-label={t("editor.table.widthOf", spot.edge + 1)} lang={langOf("editor.table.widthOf")} aria-valuemin={NARROWEST} aria-valuemax={WIDEST} aria-valuenow={Math.round(widths?.[spot.edge] ?? columnWidths(note.editor!.view, spot.table)[spot.edge] ?? NARROWEST)} style:left="{spot.x - 5}px" style:top="{spot.column.top}px" style:height="{spot.column.bottom - spot.column.top}px" onpointerdown={press} onpointermove={(event) => from && event.buttons && shift(event.clientX - from.clientX)} onpointerup={() => finish(true)} onpointercancel={() => finish(false)} {onkeydown} onkeyup={(event) => /^Arrow/.test(event.key) && finish(true)} onblur={() => from && finish(true)}></div>
  {/if}
{/if}

<style>
  button { position: absolute; z-index: 3; display: grid; place-items: center; border-radius: 7px; background: var(--card); color: var(--pencil); box-shadow: 0 0 0 1px var(--line2); }
  button:hover, button[aria-expanded="true"] { background: var(--btn); color: var(--on-btn); box-shadow: none; }
  button:active { transform: scale(0.97); }
  .row { width: 18px; height: 26px; }
  .column { width: 26px; height: 18px; }
  .column :global(svg) { transform: rotate(90deg); }
  .edge { position: absolute; z-index: 2; width: 9px; cursor: col-resize; touch-action: none; outline: 0; }
  .edge::after { content: ""; position: absolute; inset: 0 3px; width: 2px; border-radius: 1px; background: var(--ink); opacity: 0; transition: opacity 0.12s; }
  .edge:hover::after, .edge:focus::after, .edge.held::after { opacity: 1; }
  .edge:focus-visible::after { inset: 0 2px; width: 4px; border-radius: 2px; }
  .chosen { position: absolute; border-radius: 4px; background: var(--ink-soft); box-shadow: inset 0 0 0 2px var(--ink); pointer-events: none; }
  @media (forced-colors: active) { button { border: 1px solid; } .chosen { outline: 2px solid Highlight; } .edge::after { background: Highlight; } }
</style>
