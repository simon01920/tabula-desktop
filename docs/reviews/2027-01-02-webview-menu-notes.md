# The web view's own menu (KI-56): state notes

- Built: the rule in `crates/tabula-print/src/menu.rs`, COM code in its `system.rs` (`filter_menus`), called in `src-tauri/src/lib.rs` once the window is there. Check: `ONLY=webview-menu node apps/desktop/tests/render-check.mjs`.
- A test copy (`TABULA_WINDOW_AT`) tells the decision on stderr and opens no native menu, so no picture of that menu exists.
- Seen in the running app, Windows in Slovak, debug build. Website: back, forward, reload, saveAs, print, moreTools (share), inspectElement → nothing. Selected words there: copy, copyLinkToHighlight, print, moreTools, inspectElement → copy. Title of a page: emoji, undo, redo, cut, copy, paste, pasteAndMatchStyle, selectAll, other (writing direction), moreTools, inspectElement → undo to selectAll. In a website's field also "other": import passwords.
- `IsRequestedForMainFrame` was false for the app's own page too, so the frame is told by its address.
- Corrected after the [review](2027-01-02-webview-menu.md): the rows for spelling are named `spellcheck` and are taken out. The first run saw none because the title has `spellcheck="false"`.
- Without a filter all menus go off. Tried in a throw-away build that counted the filter as failed: a right click in the title asked for no menu. A `Reload` after the setting left the window empty, so there is none.
- Starts used: 7 of 8. `embeds`, `menus` and `webview-menu` passed in the last one, on the final code.
- Second round, starts used: 6 of 6. `embeds` and `menus` passed on the final code. `webview-menu` and `hostile-menu` were not reached: all parts shared one start, and `menus` ended with `ERR_NAME_NOT_RESOLVED` lines of the page itself, probably left from the hostile site before it. `spell` failed at "undone in one step" (no word marked within 8 s after Ctrl+Z), cause not known. All three have to be run again.
- For the lead: `tabula-print` now does more than print; the name was left.
