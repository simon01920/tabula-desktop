# School connections, step 2 (calendar file, exams picked in the preview): independent review

Revision c02190e against 2bd0314, 2027-01-02. Depth: critical (port, untrusted input, a write that changes the active timetable).

**Verdict: PASS with conditions** (1 to 3). The port, the bounds and the write are sound. What is missing is the way back for a student who already has a timetable.

## Findings

Before the merge
1. **The earlier timetable cannot be made active again.** The import makes the new timetable active: Today, the sidebar's subjects and the start of the timetable follow it. `setActiveTimetable` (`apps/desktop/src/lib/commands.ts:148`) is called by no view, and the old timetable's row in the sidebar's menu and under "Years" leads to `/soon/years` (`apps/desktop/src/lib/shell/Sidebar.svelte:143,190`). Proven in the app: after choosing the old one, the page is "Earlier school years … will be here later" and the new one is still active. Only Undo helps, and only while the edit is in the journal (50 edits, 30 days). The timetable's "More" menu shows the old week, but does not make it active. Before this step the app had no way to get a second timetable, so this step creates the trap. Fix: a choice in that menu calls `setActiveTimetable`; the rows under "Years" likewise.
2. **The preview does not say that the new timetable becomes the active one** (`desktop.json`, `calendar.new`): "Your other timetables stay as they are" is true and reads as if nothing else changed. Add it in English and Slovak, for example "It opens as your current timetable; switch back in the menu at the top left." / "Otvorí sa ako tvoj aktuálny rozvrh; prepnúť späť môžeš v ponuke vľavo hore." Without another timetable the sentence about the others should not appear.
3. **`docs/specs/SCHOOL_SYNC.md:84`** gives "add as new, then delete the old one" in place of "Replace". No view calls `deleteTimetable` either, so nobody can do that. Say so, and record when deleting (or "Replace") comes.

May wait, in this order
4. **"Choose for all" is not built.** With 300 events a student who wants none of them, or all as lessons, makes 300 clicks. The keywords' choice covers the usual case. Small (one menu or "all / none" for each suggestion); best before a real university export is tried.
5. **"Replace" is not built.** A student who imports the changed export of the same term gets a second timetable with the same name, and a third. Tolerable once 1 is done and if deleting timetables follows soon. Step 3 makes it less needed for connected schools.
6. `apps/desktop/src-tauri/src/commands/calendar.rs:283-293`: a subject picked by hand is lost when the last lesson is unticked, because the key changes from a name to an ID. "Fyzika" became "No subject" although the active timetable has Fyzika. It is visible in the row. An unknown key could fall back to the title's subject or to the same name.
7. `calendar.rs:342-353`: an exam that is already there shows "No subject" in the preview, although the stored one has its subject. Nothing wrong is written.
8. A file of 49,000 all-day "exam" events opens (4.6 s in the debug build) and offers "Show all 49,000", although more than 1,000 exams can never be imported. Nothing froze with 20 rows shown (worst frame 0.5 s); the button would build 49,000 rows and was not pressed. Hide it over some number or refuse such a file.
9. Nothing shows that a large file is being read: 2 to 4 s in the debug build for the slowest files, under 1 s in release.
10. Look (`CalendarDialog.svelte:166`): at the full 620 px a row with longer subject names already breaks into two lines and the two lists then start under the tick, not under the title; other rows stay on one line, so the list looks uneven. Give all exam rows the same form.
11. `apps/desktop/src/lib/commands.ts:299`: the comment about `/image` and `/file` now stands on `pickCalendar`; `pickFiles` has lost it.
12. Notices speak in the past ("was left out", "Only its first date was imported") before anything is imported. These are the phones' texts; change them there first.

## Fidelity

- `read.rs`, `expand.rs`, `singles.rs`, `pattern.rs`, `vocabulary.rs`, `text_fold.rs` and the two mutations read side by side with the Swift (`ICSImport`, `ICSExpansion`, `ICSSingleEvents`, `ICSTimetable`, `ICSSchoolText`, `ImportVocabulary`, `ShareImport`, `ShareLimits`, head of the mobile main branch). Same rules, order and limits; nothing redesigned. No difference found that changes a result.
- The Windows table: 142 names, equal to the phones' table entry by entry. Eight golden files: the same bytes as on the Android branch.
- The golden tests can fail: unfolding that keeps the space fails 2 of the 3 golden tests; `EXDATE` ignored fails all 3. Both lines were restored.
- "After accent normalisation": the phones keep "é" as the file writes it, here it is composed. It looks the same; equal names already count as one subject on both. No difference for the student.
- "BST" and "SystemV/EST5": the event is **not** dropped. Its time is taken as written, with the notice "unknown time zone … Check them". On an iPhone "BST" means a real zone, so there such a file can show other hours. Acceptable, because it is said.

## Hostile input

Commands run off the main thread. Times of `ics_hostile_review.rs`, debug / release:

| File | Time | Answer |
|---|---|---|
| 5 MB in one line | 0.1 s / 6 ms | no calendar |
| 5 MB and one byte | not read on | too large |
| repeat every second | 3 ms | first date, notice |
| daily from the year 1, twice | 2.2 s in the app | too large |
| about 550,000 `EXDATE` values (what fits in 5 MB; a million does not) | 0.8 s / 0.05 s | read |
| about 310,000 `RDATE` values | 4.1 s / 0.17 s | read, one lesson |
| 28,000 events of one UID, half of them replacements | 5.6 s / 0.26 s | too large |
| 5 MB of broken UTF-8 as a name | 16 s / 0.7 s | read, cut |
| zip, zeros, `0xFF`, cut off, `END` without `BEGIN` | under 0.1 s | a plain message |

In the app the worst frame during any refusal was 34 ms. `TABULA_CALENDAR_FILE` is read behind `if !DEV { return Dev::default() }` (`state.rs`); the page sends no path and gets none.

## The write

- The preview writes nothing (implementer's test). Import is one edit, after a backup; a failed backup stops it.
- New test: after one Undo the active timetable and every live timetable, subject, lesson, exam and break are equal to before, field by field.
- Exams alone go into the active timetable, and that is said before confirming. The same file again: all skipped, and it says so. Lessons imported twice: two timetables, as the phones' "Add as new"; two Undos take both back.
- Two devices that import the same file before they sync would each keep their own copy, since the IDs are random, as on the phones. By reading, not tested.

## The screen

Seen at 1440 and 600 px: light in English, dark in both languages. Fit to show the owner. It has the phones' parts in the phones' order; the tick in place of "leave out" and the free choice of a subject are sensible on a computer. 300 events: opens in 0.1 s, "Show all" 0.3 to 0.4 s, a tick is followed in under 30 ms, scrolling is steady (worst frame 0.12 s). Keyboard: the repository's own check reaches every control with a ring; Enter imports, Escape writes nothing. The closing message has Undo.

Slovak is informal and correct. The counts in `UNTRANSLATED.md` agree (the node test passes).

## Gates, run here

Rust 734 passed, 19 ignored; clippy, fmt, `check-deps`, `pnpm lint`, `pnpm check` clean; node 281 passed; the part "calendar import" of the render check passes. `icu_normalizer` (Unicode-3.0) and `unicode-segmentation` (MIT or Apache-2.0) were already in the program through `idna` and `tao`; both are needed for the phones' text rules.

App starts: 6 of 8. One was cut short by the reviewer's own time limit, and one gave no debug port; the same script ran on the next start. All ended.

Tests added: `crates/tabula-core/tests/ics_hostile_review.rs`, and `an_undo_gives_back_exactly_what_was_there` in `commands/tests/calendar_import.rs`.

## Not checked

The system's file dialog, macOS, a screen reader, a real export of a school. **Only the owner can check**: his own MAIS exam export (are all exams found and ticked as exams, are the hours right, does each get its subject).
