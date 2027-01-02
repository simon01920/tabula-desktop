import { arrowTarget, type Spot } from "./logic";

const focusables = (node: HTMLElement) => [...node.querySelectorAll<HTMLElement>("a[href], button, input, select, textarea, summary")].filter((item) => !item.matches(":disabled") && item.checkVisibility());
/** After a page was left because its thing is gone: the heading of the list, from where Tab goes into it. */
export function focusList() {
  const heading = document.querySelector<HTMLElement>('[data-region="page"] h1');
  if (!heading) return;
  heading.tabIndex = -1;
  heading.focus();
}
/** When an edit takes away the control that has the focus, the one that stands in its place gets it. */
export function keepFocus(node: HTMLElement) {
  let focused: HTMLElement | undefined;
  let around: HTMLElement[] = [];
  const onIn = (event: FocusEvent) => {
    focused = event.target as HTMLElement;
    around = focusables(node);
  };
  // Left on purpose, it is still there; taken away, it is not.
  const onOut = () => queueMicrotask(() => focused?.isConnected && !node.contains(document.activeElement) && (focused = undefined));
  let timer: ReturnType<typeof setTimeout> | undefined;
  // What comes in its place may need another answer first: wait until the page is quiet.
  const observer = new MutationObserver(() => {
    if (!focused || focused.isConnected) return;
    clearTimeout(timer);
    timer = setTimeout(place, 100);
  });
  function place() {
    if (!focused || focused.isConnected || document.activeElement !== document.body) return;
    const at = around.indexOf(focused);
    focused = undefined;
    const before = around.slice(0, at).findLast((item) => item.isConnected);
    const after = around.slice(at + 1).find((item) => item.isConnected);
    if (!before && !after) return; // another page
    const now = focusables(node);
    (before ? (now[now.indexOf(before) + 1] ?? before) : now[Math.max(0, now.indexOf(after!) - 1)])?.focus();
  }
  observer.observe(node, { childList: true, subtree: true });
  node.addEventListener("focusin", onIn);
  node.addEventListener("focusout", onOut);
  return () => {
    observer.disconnect();
    clearTimeout(timer);
    node.removeEventListener("focusin", onIn);
    node.removeEventListener("focusout", onOut);
  };
}

/** Arrow keys between the elements marked `data-cell="row,column,rows,columns[,lane]"`, with one tab stop for all. */
export function arrows(node: HTMLElement) {
  const cells = () => [...node.querySelectorAll<HTMLElement>("[data-cell]")];
  const stop = (on?: HTMLElement) => {
    const all = cells();
    const chosen = on ?? all.find((cell) => cell.tabIndex === 0) ?? all[0];
    for (const cell of all) cell.tabIndex = cell === chosen ? 0 : -1;
  };
  const spot = (cell: HTMLElement): Spot => {
    // Cards that flow into as many columns as fit are where they are drawn.
    const item = node.hasAttribute("data-flow") ? cell.closest("li") : null;
    if (item) return { r: item.offsetTop, c: item.offsetLeft, rs: 1, cs: 1 };
    const [r, c, rs, cs, lane] = cell.dataset.cell!.split(",").map(Number);
    return { r, c, rs, cs, lane };
  };
  const onKey = (event: KeyboardEvent) => {
    const all = cells();
    const from = all.indexOf(event.target as HTMLElement);
    if (from < 0 || event.altKey || event.ctrlKey || event.metaKey) return;
    const to = arrowTarget(all.map(spot), from, event.key);
    if (to === null) return;
    event.preventDefault();
    stop(all[to]);
    all[to].focus();
  };
  let focused: HTMLElement | undefined;
  const onFocus = (event: FocusEvent) => {
    const cell = event.target as HTMLElement;
    focused = cell.dataset.cell ? cell : undefined;
    if (focused) stop(focused);
  };
  // Every cell starts as a tab stop; this narrows it to one, again after each redraw.
  const observer = new MutationObserver(() => {
    if (focused && !focused.isConnected && document.activeElement === document.body) {
      // An edit replaced the cell that had the focus: go on in its place, or where the list ends now.
      const [r, c] = focused.dataset.cell!.split(",");
      const all = cells();
      const next = all.find((cell) => cell.dataset.cell!.startsWith(`${r},${c},`)) ?? all.at(-1);
      stop(next);
      next?.focus();
    } else stop();
  });
  observer.observe(node, { childList: true, subtree: true });
  stop();
  node.addEventListener("keydown", onKey);
  node.addEventListener("focusin", onFocus);
  return () => {
    observer.disconnect();
    node.removeEventListener("keydown", onKey);
    node.removeEventListener("focusin", onFocus);
  };
}

/**
 * For an action that takes its own control away: as soon as the focus has fallen to the document, it goes to what `find`
 * gives, else to the heading of the list. While the focus is somewhere, nothing happens.
 */
export function rescueFocus(find: () => HTMLElement | null | undefined) {
  let tries = 0;
  const timer = setInterval(() => {
    if (document.activeElement === document.body) {
      const to = find();
      if (to) to.focus();
      else if (tries > 8) focusList();
    }
    if (++tries > 20) clearInterval(timer);
  }, 50);
}
