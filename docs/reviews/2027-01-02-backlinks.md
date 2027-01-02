# QA review: backlinks ("Linked from", part of N7)

Date: 2027-01-02. Reviewer: independent QA; wrote none of the reviewed code. Reviewed: the uncommitted work on `feature/backlinks` on top of `3ff2a35`.

## Verdict: PASS WITH CONDITIONS

The store side is sound: nothing frozen changed, the table is derived and can be thrown away, and every change of a page is followed. One small fault of the interface must be fixed before the merge (C1). The rest may wait, but two points (L1, L2) belong to the step that lets a student make a link.

## Before the merge

| # | Where | Finding | Fix |
|---|---|---|---|
| **C1** | `apps/desktop/src/lib/editor/NotePanel.svelte:173`, `ui/ListRow.svelte:38` | **The text around a link is not cut to two lines.** The comment and the style ask for two (`-webkit-line-clamp: 2`), but `.entry :global(small)` of `ListRow` is the stronger rule and sets `display: block`, which turns the clamp off. Measured in the app: `display: block`, and a usual sentence of 170 characters takes **5 lines**, so 20 rows can fill several screens of the panel. None of the handed-over pictures shows it, because their sentences are short | `.from .around { … }` in place of `.around { … }`. The review's check "two lines at most" then passes |

## May wait

| # | When | Where | Finding | Fix |
|---|---|---|---|---|
| **L1** | with `[[` | `NotePanel.svelte:137` | **"No page links here yet." is also shown while the index is still filling.** After the one-time rebuild, a restored backup or a repaired index that can be wrong for up to 26 minutes (5,000 notes). Search says so in the same state (`isComplete`), this list does not. Harmless today only because nothing makes a link yet. KI-56 names it | Answer `isComplete` in `Backlinks` (`search_is_complete` exists) and show the sentence that the search uses |
| **L2** | with `[[` | `crates/tabula-store/src/search.rs:196`, `crates/tabula-notes/src/lib.rs:506` | **Two spellings of one ID are counted as one link.** A note with the ID of a page once in capitals and once in small letters gives two entries, and `INSERT OR REPLACE` keeps the last: count 1 in place of 2, and the text of the wrong one. Measured | Parse the ID before counting, or add on conflict |
| L3 | with `[[` | `lib.rs:520` | The text around the link leaves the linked page out without a mark: "See also [Vectors] for the sum" reads "See also for the sum". It also starts in the middle of a word, 60 characters before the link, without "…" | "…" where the chip stands and where the text is cut |
| L4 | N9 | `NotePanel.svelte:133` | In a mixed list the titles start at two places, 16 px apart: a page with a subject has a 32 px emblem, one without has a 16 px icon | Give the icon a box of 32 px |
| L5 | N9 | `search.rs:193` | No limit on different targets in one note. 50,000 chips to 50,000 pages are taken, need 3.4 s in the background, and a command waited up to 1.1 s for the store meanwhile, again after each edit of that note. 10,000: 0.12 s. Only a made-up file does this | Keep the first 1,000 or so |
| L6 | N9 | `NotePage.svelte` (not this step) | After a row is opened, and after going back, the focus is on the document and the panel is on "Insert" again, so a student who walks through the links starts over each time | Remember the tab of the panel |

## What was checked

**(1) The store.** DATA_MODEL and EDITOR_SCHEMA are untouched; no migration was added. `search_links` is made in `reset`, with the other search tables, and is written only through the connection that may not write anything else.

| Case | Result |
|---|---|
| The build before this one opens a profile of this one | By reading: it compares the version with `==`, sees 3, and builds its own index again. It drops the two tables it knows and leaves `search_links` alone, unused. It loses nothing. One thing to know: a page purged there leaves its text in that unused table until a newer build opens the profile |
| Upgrade from version 2, without the table; and up again with a table full of old rows | Tried: both rebuilt, 30 of 30 links right, the records byte for byte as before |
| The app ends in the middle of the rebuild | Tried after the first portion and after the first 16 notes: it goes on where it was. Emptying and making the tables is one transaction. A real loss of power was not tried |

**"26 minutes for 5,000 notes" is not the cost of this step.** It is the existing pace of the background work, 16 notes every 5 s (`state/notes.rs:48`), which the search needs for the same notes anyway. Measured with 500 notes of 31 paragraphs, optimised build: 2.4 s of work in 31 rounds, about 5 ms a note. Reading the links is 0.055 s of it, **about 2 %**; the text takes 0.061 s. So 500 notes take about 2.6 minutes before and after this step. What this step does cause is that it happens once more, because of the new version. Meanwhile the app is usable, and the search says that it is not complete.

**(2) Every change.** Tried in Rust through the commands, or in the app: link added and removed; linking page renamed, moved, to the trash (gone at once, also before the index knows), restored, purged; target to the trash, back, purged; link to itself (not listed); several links (one row, "3×"); restart (same list). In a table cell, toggle title and body, both parts of a cue row, callout, list, quotation: found, with the text. A `documentBlock` card: found, with how the page begins. The text around a link is gone from the file after a purge, byte for byte.

*A note being written now:* its link appears 10 s after the last edit (measured 10.1 s with the note still open), after closing within about 7 s. Two devices: there is no sync yet; operations from elsewhere take the same way through `append`, which queues the note (by reading).

**(3) Hostile content.** IDs that are empty, "x" or SQL are dropped. An ID of nobody is kept in the index and never listed; only pages of this profile are ever named as sources. The text is at most 200 characters, cut between characters also with emoji, and is shown as text: `<img onerror>` and `<b>` appear as written and run nothing. 50,000 chips: 0.38 s to read, no panic (see L5).

**(4) The command.** Only reads. It is in `commands!`, `build.rs`, the capability of the main window and `commands.ts` like the others; a wrong ID gives `invalidArgument`. A website in a frame that tried every command got for this one "not allowed … URL: https://hostile.example/" (the embeds part of the render check).

**(5) The interface**, 1440 and 600 px, light and dark, English and Slovak: nothing scrolls sideways. Rows are the shared `ListRow`, `SubjectTile` and `Button`, not copies. 28 links: 20 rows, "Show all (28)", then 28. Tab goes from the last row to "Show all"; Enter there shows the rest and the focus stays in the list. Enter on a row opens the page. Two refreshes of five seconds with the focus on a row and the panel scrolled: same focus, same place, **0 changes in the document**. On another tab it asks for nothing (11 s, 0 calls); the timer itself goes on and returns at once, and ends with the page. Coming back to the tab shows the rows at once. In the tray it rests, as all lists do. A screen reader gets a link named "Page 1 Biológia See also …". The rows have no animation of their own.

**(6) Texts.** "No page links here yet." / "Zatiaľ sem neodkazuje žiadna stránka." are plain and right; marked for the owner's review. `UNTRANSLATED.md`: 1018, 608 and 1013 agree with `desktop.json`.

## Gates

Rust, whole workspace, the work as it was handed over: 709 passed, 0 failed, 20 ignored. Clippy with `-D warnings`, format, `pnpm lint`, `pnpm check` (676 files, 0 problems), node 280 of 280. Render check in the app: the parts `backlinks`, `pages` and `embeds` pass; the review's own part passes but for C1. Five starts of the app.

## Tests added by this review

- `crates/tabula-notes/tests/links_review.rs`: where a link may stand; 50,000 chips (ignored, a measurement).
- `crates/tabula-store/src/notes/tests.rs`: `review_a_purged_page_leaves_no_text_around_a_link`.
- `apps/desktop/src-tauri/src/commands/tests/notes.rs`: `review_links_that_point_nowhere`, `review_the_index_of_another_build`, `review_the_rebuild_of_500_notes` (ignored, a measurement).
- `apps/desktop/tests/backlinks-in-app.mjs`, with two lines in `render-check.mjs`: `node tests/render-check.mjs backlinksReview`. It fails until C1 is fixed.

## Not checked

A real screen reader (only the tree it reads); a real loss of power; the older build itself on such a profile (read, and its effect on the file imitated); sync between devices, which does not exist yet; "Show all" with thousands of rows.
