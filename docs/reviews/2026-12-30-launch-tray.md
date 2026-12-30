# QA review: launch with preloading, slow and failed start, and closing to the tray

Date: 2026-12-30. Reviewer: independent Opus QA (wrote none of the reviewed content).

**VERDICT: PASS WITH CONDITIONS.** C1 to C3 must be closed before the merge. C4 to C6 can follow in the same branch.

The normal start, the slow start and the tray menu model are good work. The failed start is not: with the real fault it is a dead end (C1).

## 1. Reviewed content and method

- 46 uncommitted paths on `2b8efcb`, branch `feature/launch`. SHA-256 over the sorted list of `<blob of the raw bytes>  <path>` of the changed and new files that exist: `48658e9c7ac31b3aca70354a3c678c2f72d4f88c75fac75ce8d1230006171f67`.
- Code read in full: `lib.rs`, `tray.rs`, `kept.ts`, `load.svelte.ts`, `launch.ts`, `preload.ts`, `launch.js`, `launch.css`. In `state.rs`, the parts about data, closing and the switches.
- 12 starts of a fresh debug build, on the second screen, driven through the web view's debug protocol. Fixture data only. None left running.
- Not done: a physical look at the window, tray clicks, the notification, a screen reader, macOS, the full render check (the implementer's run is taken as reported).

## 2. Conditions

### C1. A failed start is a dead end (`static/launch.js`, `state.rs:202-217`, `launch.ts`)

1. **"Try again" cannot work for the real fault.** The store is opened once, in `AppState::open`; its error is kept for the life of the process and every command answers with it. "Try again" only loads the page again. Checked with a store that cannot be opened: pressed three times, the same failure three times. `TABULA_LAUNCH_FAIL` hides this, because it fails only the first answer.
2. **"Close" does not close** (read in the code; a test window always quits). It is a normal window close, so by default Tabula goes into the tray with the failed page. Starting it again only brings that page back. The only real new attempt is Quit in the tray menu, which nothing on the screen mentions.
3. **The reason is lost.** Before, the views named it in all 13 languages: file missing, damaged, already open, written by a newer version, older than the last one saved. Now every case reads "Your data could not be opened."
4. The mark is still announced as a progress bar named "Loading…" after the failure.

*Fix:*
- "Try again" after a failure starts the process again (`app.restart()` behind a command), or opens the store again in Rust.
- "Close" on the failure screen quits, whatever the setting says.
- `failed` receives the error code and shows the existing `error.*` text.
- Remove `role` and `aria-label` from the mark on failure.
- Test with a store that really cannot be opened, not only with the switch.

### C2. The rule for "the app does not open" is too wide (`launch.ts:15-20`)

Is staying on the logo right? **For a store that cannot be opened: yes**, once C1 is closed. Every command fails with the same error, so an open app would show nothing but errors, and export and backup screens do not exist yet.

**For anything else: no.** Today, the week and the subject list are all essential. If only one of them fails or never answers, the student loses every view.

*Fix:* only the `storage…` codes hold the screen. Any other failure opens the app, and the view shows its error as before. After 10.5 s of a slow local step, add "Open anyway".

RECOVERY_AND_MIGRATION §4 and §5 ask for more later: the newest good backup, Export, a support report, and **read-only opening of a newer database**. Write there that this screen becomes the recovery screen.

### C3. The kept answers go stale without an edit (`kept.ts`, `load.svelte.ts`)

**Edits are safe.** Every write of the interface goes through `planner.save`, `act`, `undo` or `redo`, and each raises the version. An answer asked before an edit and arriving after it is neither kept nor shown. Stale cases found:

| Case | Evidence | Effect |
|---|---|---|
| **Midnight** | started at 23:59:45, views opened after midnight | Tasks opened with yesterday's groups at 36 ms, right at 75 ms: a task due yesterday stood under "Today", then rows moved. Exams said "9 days", then "8 days" |
| Undo of several steps, a later one fails (`#back`, `planner.svelte.ts`) | read | the first step is done, the version is not raised: old answers stay |
| The Rust side reads newer records after `StoreError::Changed` | read | the same |
| Changes from elsewhere (sync, import, a second window) | read | none exist today; nothing tells the page when they come |

The wrong answer stands for about two frames, because the real one is asked at the same time. But with the tray as the default the app runs for days, so the first case becomes the everyday one.

*Fix:*
- Empty the cache when `day.data.date` changes and when the window comes back from the tray, then run `ahead(next)` again when idle.
- Raise the version in the `catch` of `#back` too.
- State the contract in `kept.ts`: whoever changes records outside `planner` must raise the version. Repeat it in SYNC_CONTRACT for the warm-up hook.
- Add a test for the day change.

After the first edit the preload is gone and views open as they did before. The same re-run cures that.

### C4. The hidden window keeps working (`load.svelte.ts`, `Frame.svelte:27`)

Yes, it should pause. Measured with the window hidden and the clock running: the page still reports `visible`, so nothing slows it down. **Five commands every 5 s** (`today`, `lesson_detail`, `tasks`, `timetable_week`, `day_changes`), about 60 a minute, all day. The last four are meant to run every 30 to 60 s; each new `today` answer restarts them, which is older than this change. The tray has its own clock in Rust and does not need the page.

*Fix:* `hide` tells the page, `load` stops its timers, and `focus_main` starts them again. The refresh on return already exists and is right.

### C5. "First close" for students without notifications (`state.rs`, `reminders/mod.rs:404`)

If notifications are off, nothing is said, ever. The owner's decision says the first close tells it. *Fix:* in that case say it in the app at the next opening. The text also says "in the corner of the taskbar", but Windows often puts new icons behind the arrow (seen in the earlier review), and on macOS there is no such corner. See section 5.

### C6. Wording of the measurements (`PERFORMANCE.md`): section 6

## 3. Rust side

| Check | Result |
|---|---|
| Close hides or quits | right: hides only with a tray, the setting on, and not in a test run; unit-tested |
| Tray switched off or not created | closing quits |
| Tray made, but Windows does not show the icon | the library then reports success and waits for the taskbar, so closing hides with no icon. A second start brings the window back, so nobody is locked out. Acceptable; add a comment |
| Second start | shows the hidden window and refreshes it |
| Quit in the tray | `app.exit(0)`, store closed through `Exit` |
| Hidden test copy | none possible; Close on the failure screen of a test window ended the process with code 0 |
| Failed page while hidden | the watchdog still works, the page answers |
| `hidden_for()` | right for UPDATES §5.3. After an update that starts hidden it would say `None`; the updater must set it then |
| Capabilities | exactly the two new commands; the existing test covers it |
| macOS | clicking the Dock icon of a hidden app does nothing (`RunEvent::Reopen` is not handled). Needed before the first Mac build |

**Tray menu.** The model is right and tested for lesson, break, before and after school, holidays, no timetable, and the task count. Not tested: Slovak labels, 12-hour time, the menu when the data cannot be opened.

**Language of the tray.** Windows' language instead of the app's choice is acceptable for now and matches the reminders. A Czech or German student gets an English menu. Record it as a known limit; move it when the settings screen can hand the language to Rust.

## 4. Start: preload, slow start, frames

**Preload.** The order is right. It waits for Today, the week, the subject list and the font; the rest runs behind, one after another, and a failure there is passed over. There is no time cap on the essentials; the way out replaces it. The remote hook never blocks and signals each step after 5 s; it cannot force a step that ignores the signal, and the comment says so. Memory is bounded by 200 answers, not by size: fine at these sizes.

One small risk: a question that never answers is shared by all later ones, so repeating it no longer helps until the next edit or reload.

**Slow start, both themes.**

| Check | Result |
|---|---|
| Timing | consistent with 1.5 s, then every 3 s, way out 10.5 s after the window shows (seen 12.2 s after process start); exact times are in the unit test |
| Keyboard | Tab reaches "Try again", then "Close"; visible 2 px focus ring; Enter works |
| Recovery | when the answer came, the app took over by itself |
| Reduced motion | no animation at all |
| Failure | at once; the tiles stop: no animation left, three shades at rest |
| Announcements | polite. But a new playful line is spoken every 3 s without end. Let only "longer than usual" and the way out be spoken |
| Layout | after a failure an empty line stands above the message; harmless |

**Frames.** Every frame the page painted was recorded, once per theme (12 dark, 8 light). A first attempt with screenshots every 50 ms failed, because they wait while the window is hidden. **No white, empty or wrong-coloured frame:** the first painted one is already the logo on the right backdrop, and the fade goes straight into the finished Today. Two limits:
- This shows the page, not the native window behind it. That part still rests on the older recordings.
- While recording, the swipe appeared as a jump from "no bar" to "nearly full". That is a debug build under load on a new web view profile, so no conclusion; look at it by eye.

## 5. The lines, for the owner

General remarks:
- The local lines are honest: nothing claims a server or a team.
- "Almost there…" promises something the app cannot know, and it returns every 24 s.
- The remote lines name work that may not be what is waited for ("Comparing notebooks").
- The Slovak is correct but stiff: "strúhajú sa ceruzky" is a passive. "We" is livelier and fits the owner's example. "Dog-eared corners" has a real Slovak idiom: *oslie uši*.

| # | English now | English proposed | Slovak now | Slovak proposed |
|---|---|---|---|---|
| 1 | Sharpening pencils… | keep | Strúhajú sa ceruzky… | Strúhame ceruzky… |
| 2 | Finding the right page… | keep | Hľadá sa správna strana… | Hľadáme správnu stranu… |
| 3 | This is taking longer than usual… | keep | Trvá to dlhšie ako zvyčajne… | keep |
| 4 | Smoothing out dog-eared corners… | keep | Vyrovnávajú sa rohy zošitov… | Vyrovnávame oslie uši… |
| 5 | Packing the school bag… | keep | Balí sa školská taška… | Balíme školskú tašku… |
| 6 | Putting the timetable on the desk… | keep | Rozvrh sa kladie na lavicu… | Kladieme rozvrh na lavicu… |
| 7 | Almost there… | Still on it… | Už to bude… | Stále na tom pracujeme… |
| Network 1 | Waiting for the network… | keep | Čaká sa na sieť… | Čakáme na sieť… |
| Network 2 | Still syncing your notes… | Still syncing… (only when sync is what it waits for) | Poznámky sa ešte synchronizujú… | Ešte synchronizujeme… |
| Network 3 | This is taking longer than usual… | keep | Trvá to dlhšie ako zvyčajne… | keep |
| Network 4 | The network is taking its time… | keep | Sieť si dáva načas… | keep |
| Network 5 | Collecting the latest changes… | drop | Zbierajú sa najnovšie zmeny… | drop |
| Network 6 | Comparing notebooks… | drop | Porovnávajú sa zošity… | drop |
| Network 7 | Almost there… | Still on it… | Už to bude… | Stále na tom pracujeme… |
| Slow | Your data has not opened yet. You can wait or try again. | keep | Vaše údaje sa ešte neotvorili. Môžete počkať alebo to skúsiť znova. | keep |
| Failed | Your data could not be opened. | keep, followed by the reason (C1) | Vaše údaje sa nepodarilo otvoriť. | keep, followed by the reason |
| Offline | The network does not answer. You can use the data on this computer. | The network is not answering. You can go on with the data on this computer. | Sieť neodpovedá. Môžete používať údaje v tomto počítači. | Sieť neodpovedá. Môžete pokračovať s údajmi v tomto počítači. |
| Buttons | Try again · Continue offline · Close | keep; "Quit Tabula" after a failure | Skúsiť znova · Pokračovať offline · Zavrieť | keep; "Ukončiť Tabulu" after a failure |
| First close, title | Tabula keeps running | keep | Tabula beží ďalej | keep |
| First close, text | Its icon is in the corner of the taskbar. To close Tabula completely, choose Quit Tabula there. | Its icon is next to the clock, perhaps behind the arrow. To close it completely, choose Quit Tabula there. | Jej ikona je v rohu panela úloh. Ak chcete Tabulu úplne zavrieť, vyberte tam Ukončiť Tabulu. | Jej ikona je vedľa hodín, možno pod šípkou. Ak ju chcete úplne zavrieť, vyberte tam Ukončiť Tabulu. |

The other 11 languages show the English lines, marked as English for screen readers. They need translations before a release in those languages.

## 6. Measurements

**Two starts per case cannot show "no slower".**
- Usable was 1.87 and 1.98 s without the preload, 1.84 and 2.14 s with it. The averages differ by 0.07 s, the starts of one case by up to 0.30 s.
- That rules out a large loss. It cannot tell a loss of 0.1 or 0.2 s from nothing. PERFORMANCE.md should say "a loss below about 0.3 s would not have been seen".
- The Timetable gain is believable: 124–147 against 73–95 ms, no overlap in three starts each.
- Tasks and Exams overlap: no claim of speed. For them the gain is "complete in the first frame", which the render check tests.

To claim more: ten alternating starts per case on a quiet PC, release build.

## 7. Conditions of the earlier review

| Item | State |
|---|---|
| C1 white flash, empty window | closed in the code: hidden until the page is loaded, at most 3 s. No new recording of the native window; owner looks |
| C2 "Loading…" in 13 languages | closed; right name seen in Slovak, tested for all |
| C3 the rule for "drawn" | closed by the owner's newer decision; both documents agree |
| First swipe too early | closed as far as possible: waits for the window and two frames, at most 0.1 s |
| Tray and window use the 32 px picture | open; owner looks |
| PROVENANCE year, DEVELOPMENT row | closed |
| macOS icon and start | open, before the first Mac build |

## 8. Brand, provenance, gates

- NOTICE, both `BRAND.md` files and the PROVENANCE row are present and agree. The owner's name stands only in those four places.
- The moved font is the same file, byte for byte; its licence lies beside it.
- DESIGN_SYSTEM §3.5 leaves out the week in what is made ready. Add it.
- `gates.sh frontend`: passed. `gates.sh rust` for the app: passed (76 passed, 1 ignored). No built program disappeared.

## 9. What a merge into `feature/shell` will meet

Simulated on copies, nothing written.

| File | Conflict |
|---|---|
| `build.rs`, `capabilities/main.json`, `commands.ts` | both sides add at the same place: keep both |
| `commands/mod.rs`, `today` | keep `mark_first_answer()?` **and** `updates().start()`. Decide whether updates should start even if Today fails: a broken version should still be able to update itself |
| `docs/DEVELOPMENT.md` | three switches and the longer `TABULA_WINDOW_AT` row: keep all |
| `lib.rs`, `state.rs`, `commands/tests.rs`, `PROVENANCE.md` | merge by themselves |
| **Uncommitted work there:** `Frame.svelte` | 2 conflicts |
| **Uncommitted work there:** `ui/Mark.svelte` | exists on both sides. The other one is a redrawn approximation in other colours; keep the real artwork from here. Nothing uses the one here yet |

After the merge: the updater must read `hidden_for()`, and its Settings screen needs the "When I close the window" switch, which has no interface yet.

## 10. Only the owner can check

1. A normal start: the window comes to the front **with focus** (every test ran unfocused), no white flash, the swipe looks smooth.
2. The icon in the taskbar, Alt+Tab, the title bar and the tray, on light and dark.
3. Close with the X: the window goes, the notification appears once, the icon is findable.
4. Left click, right click and double-click on the tray icon; each menu item; the menu with arrow keys and Escape.
5. Opening again: same place and size, no logo, focus in the window, keyboard works at once.
6. Quit Tabula ends the process (Task Manager).
7. Starting Tabula from the Start menu while it is in the tray.
8. The message lines in section 5: yes, no, or other words.

## 11. Re-review (2026-12-30, same reviewer)

**FINAL VERDICT: PASS.** C1 to C6 are closed. What is left (11.4) does not block the commit; the merge needs care (11.5).

Reviewed: the uncommitted work on `5b0bb15`, fingerprint made as in section 1 but without this report: `2431a25e73094f6a4c7381fe26bbb974dc054b1936f9ee6456251322e9966bba`. Four app starts, none left running. The line numbers and tables above describe the first round.

### 11.1 Conditions

| # | State | Evidence |
|---|---|---|
| C1 "Try again" | **closed** | `AppState::reopen` opens the store in the same process. The lock is held throughout, so two attempts cannot open it twice; if it is open already, nothing happens; a half-done opening is dropped. The first opening ends before the window is made, so no command can meet it half done. Run in the app with a folder that could not be made: refused while blocked, opened after the block was removed. Unit test also for "in use" by another copy. Tray, reminders and search pick up the reopened data |
| C1 "Quit Tabula" | **closed, by code** | without data a close is never turned into hiding. A test window always quits, so a run cannot tell the two apart: on the owner's list |
| C1 reasons | **closed** | all six store codes shown with their advice, in English and Slovak, by answering `today` with each code. Damaged and newer files were not produced for real. The mark no longer says "Loading…" |
| C2 only store errors hold the logo | **closed** | another error opened the app, and Today showed it |
| C2 "Open anyway" | **right and safe** | with Today held for 19 s: the app opened, Tasks worked, Today was empty and filled itself when the answer came. Nothing can be written past Rust's own lock. If the answer never comes, Today stays empty until the next write or reload |
| C3 kept answers | **closed** | every write raises the version, also a refused or failed one; so do a new day and the return from the tray; then the views are loaded ahead again. The recovery section covers midnight, the return and a failed undo |
| C4 polling while hidden | **closed** | no question in 6 s (page told as Rust tells it) |
| C5 first close without notifications | **closed** | said in the window at the next opening, once; unit test |
| C6 wording | **closed** | PERFORMANCE.md says what two starts cannot show |

The wordings of section 5 are in place, in both languages. The playful lines still take turns in a polite live region (11.4).

### 11.2 Checks

- `gates.sh frontend`: passed. `gates.sh rust` for the app: passed (130 passed, 1 ignored).
- Render check: **`empty` passed, `recovery` passed**, with the corrected midnight check. The script has no way to choose sections, so these two were run from a copy outside the repository with their code unchanged. The other sections were not run here.
- Fresh frames (`.work/launch-shots/sequence-start-2026-12-30.png`): no white, empty or wrong-coloured frame in either theme. In the light row the swipe is seen in several positions. This shows the page, not the native window.

### 11.3 Tray: "Check for updates"

Acceptable until the update screens are merged: it opens the window and starts the check, but the student sees no answer. **Do not release it like that.**

### 11.4 Left over, none blocking

1. **One stale case remains.** A task with a time becomes overdue during the day. If Tasks was loaded ahead before that time and is first opened after it, it can open with the old group until the real answer comes, about two frames. Read in the code, not run. Cheap cure: load ahead again at each lesson boundary.
2. The midnight timer uses the computer's time zone, not a fixed one chosen in the planner. The 5-second question corrects it.
3. "Continue offline" after a failed network step would also skip local steps that are still open. No network step exists yet.
4. A screen reader still hears a new playful line every 3 s.
5. With "written by a newer version" the advice is to install the newest Tabula, but the logo covers every update screen. Add "Check for updates" to that screen once the update screens are merged.

### 11.5 What the hand merge must watch

Simulated on copies against the uncommitted work in the main checkout as it was then; that work may have moved on.

| File | Watch |
|---|---|
| `Frame.svelte` | 4 conflicts. Imports: keep `untrack` **and** `getLocale`, `launch` **and** `ownUndo`. Keep both the tray's `open-view` part and the update parts. The `inert` and `entering` attributes must stay on `.app` |
| `ui/Mark.svelte` | added on both sides: keep the one from here (the real artwork) and give it the size the other one had (44) |
| `render-check.mjs` | 2 conflicts, and more than text: the other side now lets checks with the same environment share one start. `recovery` needs a start of its own, with its `early` step |
| `Toast.svelte`, `logic.test.ts` | merge by themselves |
| Sidebar foot, security banner | the logo covers both during a failed start (11.4, 5) |
| Update events while hidden | `update-prepare` must still be answered when the window rests in the tray: do not tie it to `load` or `isHidden` |
| Settings route | add the switch "When I close the window" (`window_settings`), and preload the route in `launch.ts` |
| Tray "Check for updates" | open the Updates page through `open-view`; remove the shortcut note in `tray.rs` |
| Keyboard | Ctrl+comma must do nothing while the logo is shown |

After the merge, run the whole render check once.

### 11.6 For the owner, besides section 10

- With notifications switched off for Tabula: close, open again, and the message is in the window.
- The advice texts after a failed start (`launch.js`, `storage…`) are new and need the same yes as section 5.
