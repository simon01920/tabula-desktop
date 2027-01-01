// The keys as they are written beside a command; docs/specs/SHORTCUTS.md §4 assigns them, keys.ts binds them.
const mac = /Mac/.test(navigator.userAgent);
const shown = (windows: string, apple: string) => (mac ? apple : windows);
export const KEYS = {
  bold: shown("Ctrl+B", "⌘B"),
  italic: shown("Ctrl+I", "⌘I"),
  underline: shown("Ctrl+U", "⌘U"),
  strike: shown("Ctrl+Shift+S", "⇧⌘S"),
  inlineCode: shown("Ctrl+E", "⌘E"),
  highlight: shown("Ctrl+Shift+H", "⇧⌘H"),
  link: shown("Ctrl+Shift+K", "⇧⌘K"),
  heading1: shown("Ctrl+Shift+1", "⌥⌘1"),
  heading2: shown("Ctrl+Shift+2", "⌥⌘2"),
  heading3: shown("Ctrl+Shift+3", "⌥⌘3"),
  text: shown("Ctrl+Shift+N", "⌥⌘0"),
  numbers: shown("Ctrl+Shift+7", "⇧⌘7"),
  bullets: shown("Ctrl+Shift+8", "⇧⌘8"),
  checklist: shown("Ctrl+Shift+9", "⇧⌘9"),
  quote: shown("Ctrl+Shift+B", "⇧⌘B"),
  up: shown("Alt+Shift+↑", "⌃⌘↑"),
  down: shown("Alt+Shift+↓", "⌃⌘↓"),
  homework: shown("Ctrl+Shift+M", "⇧⌘M"),
  undo: shown("Ctrl+Z", "⌘Z"),
  redo: shown("Ctrl+Y", "⇧⌘Z"),
} as const;
