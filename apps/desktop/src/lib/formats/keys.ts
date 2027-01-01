// The keys of the open note that are the page's and not the editor's (docs/specs/SHORTCUTS.md §2). Read when the key goes down,
// before anything has seen it: the editor prevents the default of every Escape, so that says nothing about whose it was.

export type Chrome = "leave" | "toggle" | "export" | "swallow";
export type State = {
  isFocusMode: boolean;
  isMac: boolean;
  /** A dialog, a menu or the slash menu is open: the keys are theirs. */
  isOpen: () => boolean;
  /** The focus is in the toolbar: Escape goes back to the text first. */
  inToolbar?: () => boolean;
};

export function chromeKey(event: Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey" | "altKey" | "shiftKey" | "isComposing">, { isFocusMode, isMac, isOpen, inToolbar }: State): Chrome | undefined {
  if (event.isComposing) return;
  const main = isMac ? event.metaKey : event.ctrlKey;
  const key = event.key.toLowerCase();
  if (key === "escape") return isFocusMode && !isOpen() && !inToolbar?.() ? "leave" : undefined;
  if (!main || event.altKey) return;
  // Never the web view's own print window, also when nothing can be exported right now.
  if (key === "p" && !event.shiftKey) return isOpen() ? "swallow" : "export";
  if (key === "f" && event.shiftKey) return isOpen() ? undefined : "toggle";
}
