<script lang="ts">
  import { afterNavigate, beforeNavigate, goto, onNavigate } from "$app/navigation";
  import { resolve } from "$app/paths";
  import { tick, untrack, type Snippet } from "svelte";
  import { getLocale, region as place, t } from "../i18n/index.svelte";
  import ContextMenu from "../ui/ContextMenu.svelte";
  import Panel from "../ui/Panel.svelte";
  import Toast from "../ui/Toast.svelte";
  import PageDialogs from "../views/PageDialogs.svelte";
  import { newPage } from "../views/pageActions.svelte";
  import Palette from "./Palette.svelte";
  import Tooltip from "../ui/Tooltip.svelte";
  import type { LessonView } from "../bindings/LessonView";
  import { timetableWeek, today } from "../commands";
  import { formatTime } from "../views/format";
  import { load } from "../views/load.svelte";
  import { untilMidnight } from "../views/logic";
  import { keepFocus } from "../views/nav";
  import { planner } from "../views/planner.svelte";
  import Quit from "../editor/Quit.svelte";
  import SecurityBanner from "../updates/SecurityBanner.svelte";
  import Unsaved from "../updates/Unsaved.svelte";
  import { updates } from "../updates/updates.svelte";
  import Backdrop from "./Backdrop.svelte";
  import { countdown } from "./countdown";
  import { change, Entrance, mayCopy, pageOf } from "./entrance";
  import { loadAhead, start } from "./launch";
  import { motionNow } from "./motion.svelte";
  import { OwnUndo } from "./ownUndo";
  import ResizeHandle from "./ResizeHandle.svelte";
  import { shell, SIDEBAR } from "./shell.svelte";
  import Sidebar from "./Sidebar.svelte";
  import TitleBar from "./TitleBar.svelte";

  let { children }: { children: Snippet } = $props();
  const mac = /Mac/.test(navigator.userAgent);
  let scroller = $state<HTMLElement>();
  let outgoing = $state<HTMLElement>();

  const day = load(today, 5_000);
  shell.day = day;
  const week = load(() => timetableWeek(), 60_000);
  const lessons = $derived<LessonView[]>(week.data?.week?.days.find((item) => item.date === day.data?.date)?.lessons ?? []);
  const now = $derived(countdown(day.data, lessons));
  // The launch screen (app.html) covers the window until the first view can work; then the parts come in, once.
  let launch = $state<"loading" | "entering" | "done">("loading");
  $effect(() => {
    start().then((seen) => {
      launch = seen ? "entering" : "done";
      setTimeout(() => (launch = "done"), 400);
    });
  });

  // Tomorrow every answer is another one: ask at midnight, and let nothing kept count when the day has changed.
  $effect(() => {
    if (!day.data) return;
    const timer = setTimeout(day.refresh, untilMidnight(day.data.now) + 20);
    return () => clearTimeout(timer);
  });
  const date = $derived(day.data?.date);
  let lastDate: string | undefined;
  $effect(() => {
    if (date && lastDate && date !== lastDate) untrack(() => planner.version++);
    lastDate = date ?? lastDate;
  });
  // Into the tray and back (src-tauri/src/lib.rs). `detail`: what the first close should have said.
  $effect(() => {
    const hide = () => (shell.isHidden = true);
    const show = (event: Event) => {
      shell.isHidden = false;
      planner.version++;
      const { detail } = event as CustomEvent<string | null>;
      if (detail) planner.toast = { text: detail, isLong: true };
    };
    addEventListener("app-hidden", hide);
    addEventListener("app-shown", show);
    return () => {
      removeEventListener("app-hidden", hide);
      removeEventListener("app-shown", show);
    };
  });
  // What the launch loaded ahead is gone with every change: again, once it is quiet.
  $effect(() => {
    if (!planner.version || launch === "loading" || shell.isHidden) return;
    const timer = setTimeout(loadAhead, 1_000);
    return () => clearTimeout(timer);
  });

  // The minutes change with the clock, not at the next regular question.
  $effect(() => {
    const left = day.data?.remainingMs ?? day.data?.untilNextMs;
    if (left == null) return;
    const timer = setTimeout(day.refresh, Math.max(1_000, (left % 60_000) + 20));
    return () => clearTimeout(timer);
  });
  // Spoken once when a lesson or a break begins, never for the minutes.
  const spoken = $derived(
    now ? `${now.isBreak ? t("countdown.break") : now.lesson.subject.name}, ${t("today.hero.until", formatTime(place(), now.isBreak ? now.lesson.startTime : now.lesson.endTime))}` : "",
  );

  $effect(() => updates.ask(getLocale()));
  let banner = $state(0);

  // The tray menu opens the window on a view (src-tauri/src/lib.rs). An open dialog may hold input, so it stays.
  const views: Record<string, () => unknown> = {
    today: () => goto(resolve("/")),
    timetable: () => goto(resolve("/timetable")),
    tasks: () => goto(resolve("/tasks")),
    updates: () => goto(resolve("/settings/[[what]]", { what: "updates" })),
    // A new address every time: the page of tasks starts anew with its line for a new one open.
    homework: () => goto(resolve(`/tasks?new=homework&at=${Date.now()}`)),
  };
  $effect(() => {
    const open = (event: Event) => {
      if (!document.querySelector("dialog[open]")) views[(event as CustomEvent<string>).detail]?.();
    };
    addEventListener("open-view", open);
    return () => removeEventListener("open-view", open);
  });

  beforeNavigate(() => shell.leaving(scroller?.scrollTop ?? 0));
  afterNavigate(async (navigation) => {
    const top = shell.arrived(navigation.type === "enter" ? 0 : navigation.type === "popstate" ? navigation.delta : undefined);
    shell.closeOverlay();
    await tick();
    cancelAnimationFrame(filling);
    scrollBack(top);
    turnPage();
  });
  /** The kept answers fill the page in the next frames: until it is long enough, or the student scrolls. */
  let filling = 0;
  function scrollBack(top: number, frames = 30) {
    scroller?.scrollTo({ top });
    const reached = scroller?.scrollTop;
    if (reached !== undefined && reached < Math.floor(top) && frames) filling = requestAnimationFrame(() => scroller?.scrollTop === reached && scrollBack(top, frames - 1));
  }

  // The old page leaves while the new one comes in (docs/DESIGN_SYSTEM.md §3.5). It is a copy, made just before SvelteKit
  // replaces the page: lifeless, and beside the page, so that nothing finds it that looks for something in the page.
  const entrance = new Entrance();
  let isKeyboard = false;
  let arriving: Animation | undefined;
  const stay = () => {};
  let turnPage = stay;
  /** Ends what moves. `next`: the copy that leaves from now on. */
  function rest(...next: Node[]) {
    arriving?.cancel();
    arriving = undefined;
    // eslint-disable-next-line svelte/no-dom-manipulating -- Svelte renders nothing in there
    outgoing?.replaceChildren(...next);
  }
  onNavigate((navigation) => {
    const { from, to } = navigation;
    turnPage = stay;
    const may = entrance.may(from?.url, to?.url, performance.now(), isKeyboard);
    if (!scroller || !from || !to || pageOf(from.url) === pageOf(to.url)) return;
    const motion = motionNow();
    if (!may || launch !== "done" || motion === "none") return void (turnPage = () => rest());
    // Back is a step back in the history, or a link that looks like one.
    const isBack = navigation.type === "popstate" ? navigation.delta < 0 : navigation.type === "link" && !!(navigation.event.target as Element | null)?.closest(".crumb");
    const { opacity, transform } = getComputedStyle(scroller);
    const steps = change(motion, isBack, getComputedStyle(document.documentElement).getPropertyValue("--move").trim(), { opacity, transform });
    // Counting costs no layout.
    const [copy, placeIt] = mayCopy(scroller) ? copyOf(scroller) : [];
    turnPage = () => {
      turnPage = stay; // or the copy stays in memory
      rest(...(copy ? [copy] : []));
      placeIt?.();
      copy?.animate(steps.out, { duration: steps.duration, fill: "forwards" });
      arriving = scroller?.animate(steps.in, steps.duration);
      arriving?.addEventListener("finish", () => rest());
    };
  });
  /** A page as it stands, and what puts its scrolled parts in their place once it is in the document. */
  function copyOf(page: HTMLElement) {
    const copy = page.cloneNode(true) as HTMLElement;
    const all = (node: HTMLElement) => [node, ...node.querySelectorAll("*")];
    const copies = all(copy);
    const scrolled: [Element, number, number][] = [];
    for (const [index, node] of all(page).entries()) {
      if (node.scrollTop || node.scrollLeft) scrolled.push([copies[index], node.scrollLeft, node.scrollTop]);
      if (node instanceof HTMLSelectElement) (copies[index] as HTMLSelectElement).selectedIndex = node.selectedIndex; // not copied
    }
    for (const node of copy.querySelectorAll("dialog")) node.remove();
    return [copy, () => scrolled.forEach(([node, left, top]) => node.scrollTo({ left, top, behavior: "instant" }))] as const;
  }
  // No motion from now on also ends the one that runs.
  $effect(() => {
    if (motionNow() === "none") rest();
  });

  const region = (name: string) => document.querySelector<HTMLElement>(`[data-region="${name}"]`);
  const inside = (name: string) => region(name)?.contains(document.activeElement);
  const enter = (name: string) => {
    const node = region(name);
    (name === "sidebar" ? node?.querySelector<HTMLElement>('[aria-current="page"], button') : node)?.focus();
  };
  // Focus follows an overlay in, wherever it was opened from, and goes back to the button that opens it.
  let shown: typeof shell.overlay;
  $effect(() => {
    const now = shell.overlay;
    if (now && now !== shown) enter(now);
    shown = now;
  });
  async function toggle(name: "sidebar" | "inspector") {
    const had = inside(name);
    if (name === "sidebar") shell.toggleSidebar();
    else shell.toggleInspector();
    await tick();
    if (had && !region(name)) document.querySelector<HTMLElement>(`[data-toggle="${name}"]`)?.focus();
  }
  function otherRegion(step: number) {
    const names = ["banner", "sidebar", "page", "inspector", "toast"].filter(region);
    const at = names.findIndex(inside);
    enter(names[(at < 0 ? (step > 0 ? 0 : names.length - 1) : at + step + names.length) % names.length]);
  }
  /** docs/specs/SHORTCUTS.md §2, as far as the commands exist. */
  function command(event: KeyboardEvent): (() => unknown) | undefined {
    const { code, key, altKey: alt, shiftKey: shift } = event;
    const main = mac ? event.metaKey : event.ctrlKey;
    const other = mac ? event.ctrlKey : event.metaKey;
    if (key === "Escape") {
      const open = shell.overlay;
      return open && !document.querySelector("[popover=auto]:popover-open") ? () => toggle(open) : undefined;
    }
    if (key === "F6") return () => otherRegion(shift ? -1 : 1);
    if (mac ? main && other && code === "KeyS" : alt && shift && !main && code === "KeyS") return () => toggle("sidebar");
    if (mac ? main && alt && code === "KeyI" : alt && shift && !main && code === "KeyI") return () => toggle("inspector");
    if (mac ? main && (key === "[" || (other && key === "ArrowLeft")) : alt && !main && !shift && key === "ArrowLeft") return () => shell.canGoBack && history.back();
    if (mac ? main && (key === "]" || (other && key === "ArrowRight")) : alt && !main && !shift && key === "ArrowRight") return () => shell.canGoForward && history.forward();
    // By the letter: Z and Y change places on Slovak, Czech and German keyboards. Text fields keep their own undo.
    if (main && !other && !alt && !(document.activeElement?.matches("input:not([type=checkbox]), textarea, [contenteditable]") && ownUndo.has(document.activeElement as HTMLInputElement))) {
      const letter = key.toLowerCase();
      if (letter === "z") return () => (shift ? planner.redo() : planner.undo());
      if (letter === "y" && !shift && !mac) return () => planner.redo();
    }
    if (!main || other || alt || shift) return;
    // Digits by their place on the keyboard: Slovak and Czech layouts need Shift for them.
    if (code === "Digit1") return () => goto(resolve("/"));
    if (code === "Digit2") return () => goto(resolve("/timetable"));
    if (code === "Digit3") return () => goto(resolve("/tasks"));
    if (code === "Digit4") return () => goto(resolve("/exams"));
    if (key === "k") return () => (shell.palette = true);
    if (key === "n") return () => event.repeat || newPage(); // one page for one press
    if (key === ",") return () => goto(resolve("/settings/[[what]]", {}));
  }
  const ownUndo = new OwnUndo();
  function onkeydown(event: KeyboardEvent) {
    isKeyboard = true;
    // On every page: the web view would show its own print window (lib/formats/keys.ts has the note's).
    if ((mac ? event.metaKey : event.ctrlKey) && !event.altKey && !event.shiftKey && event.key.toLowerCase() === "p") event.preventDefault();
    // Nothing under the launch screen: its own buttons are ordinary ones.
    const run = launch === "loading" || event.defaultPrevented || document.querySelector("dialog[open]") ? undefined : command(event);
    if (!run) return;
    event.preventDefault();
    run();
  }
  /** Until notes take files, a dropped one is refused: the web view would open it in place of the app. */
  function refuseFiles(event: DragEvent) {
    if (!event.dataTransfer?.types.includes("Files")) return;
    event.preventDefault();
    event.dataTransfer.dropEffect = "none";
  }
  /** A click beside an overlay closes it; its own button already does. */
  function onpointerdown(event: PointerEvent) {
    isKeyboard = false;
    const target = event.target as Element;
    if (shell.overlay && !target.closest('[data-region="sidebar"], [data-region="inspector"], [data-region="toast"], [data-toggle], [popover], dialog')) shell.closeOverlay();
  }
</script>

<svelte:window bind:innerWidth={shell.width} {onkeydown} {onpointerdown} oninput={(event) => ownUndo.typed(event.target as HTMLInputElement)} ondragover={refuseFiles} ondrop={refuseFiles} />

<Backdrop />
<div class={["app", { entering: launch === "entering" }]} inert={launch === "loading" || updates.isLeaving} style:--top="{banner ? 60 + banner : 50}px" style:--side-w="{shell.sidebarWidth}px" style:--left={shell.sidebarOpen && !shell.sidebarFloats ? "var(--side-w)" : "0px"} style:--right={shell.inspectorOpen && !shell.inspectorFloats ? "306px" : "0px"}>
  {#if shell.sidebarOpen}
    <Sidebar today={day.data} countdown={now} />
    {#if !shell.sidebarFloats}<ResizeHandle label={t("nav.resize")} width={shell.sidebarWidth} {...SIDEBAR} onresize={(width) => shell.resizeSidebar(width)} />{/if}
  {/if}
  <main tabindex="-1" data-region="page">
    <div class="scroll" bind:this={scroller} {@attach keepFocus}>{@render children()}</div>
  </main>
  <div class="outgoing" bind:this={outgoing} inert aria-hidden="true"></div>
  {#if shell.inspectorOpen}
    <aside class={{ floats: shell.inspectorFloats }} aria-label={t("nav.detailsPanel")} tabindex="-1" data-region="inspector">
      <Panel float={shell.inspectorFloats}><div class="body" {@attach keepFocus}>{@render shell.details?.()}</div></Panel>
    </aside>
  {/if}
  <TitleBar {mac} countdown={now} />
  {#if updates.status?.security}<SecurityBanner status={updates.status} security={updates.status.security} bind:height={banner} />{/if}
  <p class="hidden" role="status">{spoken}</p>
  <Unsaved />
  <PageDialogs />
  {#if shell.palette}<Palette />{/if}
  <Quit />
  <!-- After the launch screen: its time to be read must not run out beneath it. -->
  {#if launch !== "loading"}<Toast />{/if}
</div>
<!-- Outside: it also speaks while the app is inert. -->
<p class="hidden" role="status" data-spoken="updates">{launch === "loading" ? "" : updates.spoken}</p>
<ContextMenu />
<Tooltip />

<style>
  .app { display: grid; grid-template-columns: var(--left) minmax(0, 1fr) var(--right); grid-template-rows: var(--top) minmax(0, 1fr); position: relative; height: 100vh; overflow: hidden; background: var(--pane); backdrop-filter: var(--blur); }
  main { grid-area: 2 / 2; min-width: 0; min-height: 0; overflow: hidden; position: relative; }
  .outgoing { grid-area: 2 / 2; min-width: 0; min-height: 0; overflow: hidden; position: relative; pointer-events: none; }
  .outgoing:empty { display: none; }
  main:focus-visible { outline-offset: -2px; border-radius: 12px; }
  .scroll { height: 100%; overflow: hidden auto; scrollbar-gutter: stable; }
  /* The smallest window at 400 %: too narrow for some words, so they can be reached sideways. */
  @media (max-width: 199px) { .scroll { overflow-x: auto; } }
  /* 8 px in every web view; .pad takes them off its right padding, so nothing shifts. */
  .scroll::-webkit-scrollbar { width: 8px; }
  .scroll::-webkit-scrollbar-thumb { border-radius: 4px; background: transparent; }
  .scroll:hover::-webkit-scrollbar-thumb { background: var(--line2); }
  aside { grid-area: 2 / 3; min-height: 0; min-width: 0; padding: 0 12px 12px 0; }
  aside:focus-visible { outline: 0; }
  aside:focus-visible > :global(div) { outline: 2px solid var(--ink); outline-offset: -2px; }
  .body { padding: 16px 17px 60px; }
  .entering > :global(*) { animation: rise 0.2s var(--out) backwards; }
  .entering > :global(header) { animation-delay: 0.04s; }
  .entering > main { animation-delay: 0.08s; }
  .entering > aside { animation-delay: 0.12s; }
  @keyframes rise { from { opacity: 0; transform: translateY(6px); } }
  /* In a grid even a fixed box is placed inside its grid area, so it gives that up. */
  .floats { grid-area: auto; position: fixed; right: 0; top: var(--top); bottom: 0; width: 306px; z-index: 20; }
  @media (max-width: 599px) { .floats { width: 100%; padding-left: 12px; } }
  .floats { animation: enter 0.2s var(--drawer); }
  @keyframes enter { from { transform: translateX(100%); } }
</style>
