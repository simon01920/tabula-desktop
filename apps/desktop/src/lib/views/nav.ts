import { arrowTarget, type Spot } from "./logic";

/** Arrow keys between the elements marked `data-cell="row,column,rows,columns[,lane]"`, with one tab stop for all. */
export function arrows(node: HTMLElement) {
  const cells = () => [...node.querySelectorAll<HTMLElement>("[data-cell]")];
  const stop = (on?: HTMLElement) => {
    const all = cells();
    const chosen = on ?? all.find((cell) => cell.tabIndex === 0) ?? all[0];
    for (const cell of all) cell.tabIndex = cell === chosen ? 0 : -1;
  };
  const spot = (cell: HTMLElement): Spot => {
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
  const onFocus = (event: FocusEvent) => {
    const cell = event.target as HTMLElement;
    if (cell.dataset.cell) stop(cell);
  };
  // Every cell starts as a tab stop; this narrows it to one, again after each redraw.
  const observer = new MutationObserver(() => stop());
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
