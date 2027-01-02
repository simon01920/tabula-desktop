# The web view's own menu (KI-56): state notes

- Built: the rule in `crates/tabula-print/src/menu.rs`, COM code in its `system.rs` (`filter_menus`), called in `src-tauri/src/lib.rs` once the window is there. Check: `ONLY=webview-menu node apps/desktop/tests/render-check.mjs`.
- A test copy (`TABULA_WINDOW_AT`) tells the decision on stderr and opens no native menu, so no picture of that menu exists.
- Seen in the running app, Windows in Slovak, debug build. Website: back, forward, reload, saveAs, print, moreTools (share), inspectElement → nothing. Selected words there: copy, copyLinkToHighlight, print, moreTools, inspectElement → copy. Title of a page: emoji, undo, redo, cut, copy, paste, pasteAndMatchStyle, selectAll, other (writing direction), moreTools, inspectElement → undo to selectAll. In a website's field also "other": import passwords.
- `IsRequestedForMainFrame` was false for the app's own page too, so the frame is told by its address.
- The name `spellCheck` is from Microsoft's documentation; no such row was seen on "wrold helllo" in a title.
- Starts used: 7 of 8. `embeds`, `menus` and `webview-menu` passed in the last one, on the final code.
- For the lead: `tabula-print` now does more than print; the name was left.
