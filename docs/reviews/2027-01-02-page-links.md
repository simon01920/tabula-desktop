# Review: links to pages in a note (`[[`)

Reviewed: branch `feature/page-links`, uncommitted work on top of `0251746`, 2027-01-02.

**Verdict: pass with conditions.** The core is right: the format is untouched, the chip is honest about what it points at, nothing typed is lost by Escape. Conditions 1 to 6 come before the merge; the first is a note that no longer opens.

## Before the merge

1. **A chip without a page ID makes the whole note unopenable** (high). `PageChip.svelte:38` calls `pageHref(id ?? "")`; SvelteKit's `resolve` throws on an empty value. The exception goes up through the node view and the page shows "500 Internal Error". Proved with a stored note: the Rust check took a `pageChip` without `pageId` (the schema's default is `null`), and the note could not be opened any more. Before this change the generic chip drew it. The same call throws in `NoteEditor.svelte:92` (Enter on the selected chip). Fix: no `pageHref` without an ID; such a chip is "Page not found" at once. Add a test with a missing ID. The other odd IDs (`nope`, `../../settings`, an unknown UUID) read "Page not found" and do not crash.
2. **`/page` is reserved for the AI page** (the lead's known condition, confirmed: EDITOR line 44 and the row "Slash menu", line 86). `insert.ts:44` must have `commands: ["link"]` only, and EDITOR line 48 must lose `/page`. No test names the command, so add an assertion that `/page` does not find this item.
3. **Redo can leave the new page in the trash while its link is back** (medium). Redo goes through `planner.undo()` and remembers only the last page (`NoteEditor.svelte:59-68`). Measured: undo and redo in quick succession give a chip "Deleted page" with the page in the trash; two new pages, both undone and both redone, give "Qfour" and "Deleted page". One slow undo and redo is right. Fix: for `page:` call `restorePage(id)` (it exists in `commands.ts`), after the deletion has been answered; no `gone` needed.
4. **Undo moves the page to the trash and says nothing** (medium). The deletion is `quiet` (`NoteEditor.svelte:66`), so no toast appears; a page that another device has written in since goes too (measured: deleted, no word). The trash is the right place, and nothing is lost, but the student must be told. Fix: leave out `true`; the text "Moved to Recently deleted" exists. Say it in EDITOR line 48 too.
5. **`[[Cell /ta` opens two menus on top of each other, and Enter goes to the hidden one** (medium). The typed `/ta` was replaced by a table. Titles such as "Biology / cells" are ordinary. Fix: `slashes.allow` also refuses while the page menu is open (`NoteEditor.svelte`, `allow` of the slash extension).
6. **A read-only note is drawn anew every 30 seconds and at every focus** (medium, new with this change). `read` in `NotePage.svelte:189` now depends on `note.pages`, whose reference changes with every answer. Measured: after one focus event the paragraph was another element and the selected text was no longer selected; open toggles and website cards would be reset too. Fix: update only the chips, or depend on a derived string of the linked pages' IDs and titles.

## Should follow soon

7. **The menu opens, and holds the keys, when the caret only passes an old `[[`** (`NoteEditor.svelte`, `allow`). With "one [[Cel" left in a note, setting the caret behind it opened the menu; Arrow down then moved in the menu instead of to the next line, and Enter would replace the text by a link. The same after pasting `m = [[Cel`. Opening only after typing (`shouldShow` with `transaction.docChanged`) would do. Undo brings the text back.
8. **Back from a linked page returns to the top of the note**, not to the link: scrolled to 1,886 px before, 0 after. The frame restores the place of its own scroller only (`Frame.svelte:120-134`), so this is older than the change, but links make it felt.
9. Enter on a selected "Deleted page" or "Page not found" chip opens its address although it is no link and a click does nothing (`NoteEditor.svelte:88-94`). For a deleted page that leads to the useful notice "Restore it to edit it"; for an unknown one to "Something went wrong"; `../../settings` led to the settings (routes of the app only, harmless). Let Enter do nothing for an unknown page, and click and Enter do the same for a deleted one.
10. Slovak: "Zmazaná stránka" is a third word for the same thing; the app says "odstránené" for pages ("Nedávno odstránené"). Proposal: "Odstránená stránka". The rest is plain and informal.
11. A link put before an existing space leaves two spaces (`page-links.ts:26`).
12. The chip's words stand about 2 px below the line's (the tile, not the title, gives the baseline): `editor.css:171`.
13. A selected chip has two outlines, a square one around the rounded one: the general rule for selected blocks also meets the chip’s holder (`editor.css`). DESIGN_SYSTEM asks for one.
14. A page deleted since is exported with its old title (`files.ts:39`), while the note says "Deleted page"; the clipboard then says "Page link". Acceptable, but not written down.
15. If the editor is closed or locked while the new page is being made, the page stays without a link and without a word (`NoteEditor.svelte:76-84`).

## What was checked

| | Result |
|---|---|
| Format | No Rust file is changed; `pageChip` in `crates/tabula-notes/src/check.rs` is as frozen. The stored chip holds `pageId` alone. Notes written through the app were accepted by the Rust check |
| Two devices | A chip made on one appears on the other; undo and redo too (new test) |
| New page | Under the note's subject; one undo takes link and page; the page leaves the lists and lies in the trash. After Back, the editor is new, so Ctrl+Z does not touch a page the student went to and wrote in |
| `[[` | Opens in table cells, callouts, both sides of a cue row, toggle titles, headings, checklists. Stays text in code blocks, inline code and the page's title. `[[1,2],[3,4]]` stays text. After Escape the text stays and the menu stays shut while typing goes on. With no match, Enter is a new line |
| IME, dead keys | By reading: nothing opens while `view.composing`, and keys of a composition are not taken |
| Markup in titles | `<img src=x onerror=…> **b** & "q"` is text in the menu, the chip, the copied HTML and the copied text |
| 5,000 pages | 13 to 22 ms from a typed letter to the drawn rows; the list itself 155 ms in a debug build |
| The chip | One character for the arrows and Backspace. Renamed, trashed, restored and purged pages are followed without a reload: "Deleted page", the title again, "Page not found" |
| The timer | The 30 s refresh was there before; it stops with the page and rests in the tray |
| Copy | To another note of the app the link survives; to another program the title, without the ID |
| Exports | Title in every format; "where links to pages lead" is plain in the closing message |
| 600 px, both themes | The menu fits (207 to 553 px of 600) and both themes are readable |
| Accessibility tree | The chip is a link named by the title; the menu is a list box with named options, the chosen one marked, and the text field points at it |
| Animations None | By reading: the menu uses the shared popover, which the one rule in `launch.css` stills; the new styles move nothing |
| Read-only note | The chip opens its page; nothing can be made |

`pnpm lint`, `pnpm check`: clean. `node --test`: 298 pass, and 3 new ones. `cargo test -p tabula-notes`: pass. Render check: `page-links` and `spell` pass. Texts: 1,035, as `UNTRANSLATED.md` says.

Added by the review: `apps/desktop/tests/page-links-review.test.ts` (two devices; the title in text, HTML, Word and Markdown; 5,000 pages). The in-app steps were a temporary script, removed again. Starts of the app: 5 (spell 1, page-links 1, the review’s steps 3).

## Not checked

- PDF and the print dialog with a link in the note (the HTML behind them was).
- A real screen reader, a real IME, macOS.
- Real synchronisation between two devices: only two documents in one process.
