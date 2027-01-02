// Which commands a thing has (DESIGN_SYSTEM §8.11). An element says so with `{@attach offer(() => […])}`; a right click
// on it or inside it, the menu key and Shift+F10 then open them in the house menu (ContextMenu.svelte).
import type { IconName } from "./icons";

export type Command = {
  label: string;
  /** For a label that is an English stand-in. */
  lang?: string;
  icon?: IconName;
  /** Its shortcut, as text. */
  keys?: string;
  danger?: boolean;
  checked?: boolean;
  /** Why it does nothing now: it stays reachable, and says so. */
  reason?: string;
  run?: () => unknown;
  /** Takes the menu's place, under this row. */
  sub?: Command[];
};
/** `of`: the name of the thing, for the name of its menu. */
type Some = (Command | false | null | undefined | "")[] & { of?: string };
export const named = (of: string, some: Some) => Object.assign(some, { of });
/** Asked when the menu opens, never before. */
export type Offer = () => Some | Promise<Some>;

const offers = new WeakMap<Element, Offer>();
function register(node: Element, get: Offer) {
  offers.set(node, get);
  return () => {
    // The page that comes may have taken the place already.
    if (offers.get(node) === get) offers.delete(node);
  };
}

/** The commands of this element and of what is inside it. */
export const offer = (get: Offer) => (node: Element) => register(node, get);
/** What the whole page region offers where nothing else does: what can be made there. Put it on any element of the view. */
export const area = (get: Offer) => (node: Element) => register(node.closest('[data-region="page"]') ?? node, get);

/** The innermost element with commands. While a dialog is open only its own things answer; inside a menu nothing does. */
export function answer(target: Element | null, dialog: Element | null): Offer | undefined {
  for (let node = target; node; node = node.parentElement) {
    if (node.hasAttribute("popover")) return;
    const get = offers.get(node);
    if (get) return !dialog || dialog.contains(node) ? get : undefined;
  }
}

export const listed = (some: Some) => some.filter((item): item is Command => !!item);

const typed = ["text", "search", "url", "email", "tel", "password", "number"];
/** A field for words keeps the web view's own edit menu: only that one can paste without asking for the clipboard. */
export function isTextField(node: Element) {
  // A tick box inside the note's text is no place for words: an input is judged by its own type first.
  if (node.localName === "input") return typed.includes((node as HTMLInputElement).type);
  const editable = node.closest("textarea, [contenteditable]");
  return !!editable && editable.getAttribute("contenteditable") !== "false";
}
