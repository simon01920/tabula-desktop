# Review: update screens (step 2 of the updates) and the Settings page

Date: 2026-12-30. Reviewer: independent QA; wrote none of the code. Scope: the uncommitted work in `apps/desktop` on `feature/shell`, on top of `5b0bb15`. No code was changed and no test was added.

**VERDICT: PASS WITH CONDITIONS** (C1 to C5; all are small).

- **FIDELITY: very high.** Footer line, popover, security line, toast and Settings → Updates match the drawings; nothing moves when the line appears.
- **BEHAVIOUR: good.** Every state shows the right thing. One remembered answer can lose text, and the question ignores why the app wants to close.

## 1. Conditions

| # | Where | Problem | Fix |
|---|---|---|---|
| C1 | `updates.svelte.ts`, `#isDropped` | **"Don't save" can count for a later form.** After the nine seconds the choice is kept until the next `update-prepare`. If the restart does not lead to one, because the state has changed meanwhile, it stays. Reproduced: "Don't save", no new question from the back-end; a later prepare with a typed task was answered `ready` at once, without asking. That text would be lost | forget the choice when `update_restart` answers with a state other than `preparing`, and use it only for the forms that were open then |
| C2 | same, `#prepare` | **`reason` is ignored.** For `tray`, §5.3 says: an open form means stop. Instead the question opens in the hidden window and stays; "Save", days later, restarts the app in front of the student. For `quit`, a late answer calls `update_restart`, so the app comes back although the student wanted to close it | `tray`: answer `unsaved` at once, ask nothing. `quit`: after a late answer quit, do not restart (needs step 3, section 4) |
| C3 | `UpdateFoot.svelte`, `Popover label` | **The popover is always announced as "Security update"**, also for an ordinary one | its title as the name; the security name only when `security` is set |
| C4 | `UpdateSettings.svelte`, `role="status"` on the line | **Noisy.** During a download a screen reader hears "Downloading, 1 of 14 MB", "2 of 14 MB" … fourteen messages; `ready` is said twice, here and by the hidden line of the frame. §6 allows start and end only | announce the results of a check here ("checking", "up to date"), and leave the rest to the frame |
| C5 | `Frame.svelte`, `keepsUndo` | **The Ctrl+Z fix works only until the quick-add field was used once.** Field untouched: the deleted last task comes back. After typing in it and pressing Escape: Ctrl+Z does nothing | after deleting the last task put the focus on the heading, not into the field; or forget "typed" when the field is emptied by the app |

## 2. Should be fixed soon

- **S1.** While the unsaved question is still open after nine seconds, the app announces and shows "Tabula is still finishing something. Try again in a moment." That is untrue here. Say nothing for `unsaved` while the question is open.
- **S2.** `metered` looks like any "available". Text in section 4.
- **S3.** Slovak footer words, section 3.
- **S4.** In Settings a security update offers "Download", the banner beside it "Update now". Use "Update now" in both.
- **S5.** "Checked a minute ago" stays as long as the page is open and nothing changes. Recalculate once a minute.
- **S6.** If the status cannot be read, Settings → Updates is a heading and nothing else. Show the usual error.
- **S7.** The unsaved question does not link its second sentence (`aria-describedby`).
- **S8.** "What this means" stays unfolded the next time, also for another version.

## 3. Copy

English agrees with §6 word for word, in every state, popover, switch and toast. Texts without a drawing follow its tone.

Slovak is correct and natural in the long texts. The footer words:

| English | Now | Judgement | Better, fits also at 1024 |
|---|---|---|---|
| Update available | Nová verzia | good | – |
| Update ready | Nová verzia čaká | good | – |
| Installs later | Nainštaluje sa | loses "later" | **Inštalácia neskôr** |
| Update failed | Nepodarilo sa | what did not? | **Neaktualizované** |
| Update by hand | Treba ručne | clipped speech | **Ručná inštalácia** |
| Update needed | Aktualizujte | good | – |
| Others | Sťahuje sa, Pripravuje sa, Čaká na internet, Nenainštalované, Málo miesta | good | – |

I measured the first in the app at 252 px and at the narrower sidebar; the other two are shorter than the longest word that fits, but were not measured. "Aktualizácia zlyhala" and "Aktualizujte ručne" fit only at full width.

## 4. The contract problems

| # | Is the workaround acceptable? | What step 3 must change |
|---|---|---|
| 1. Ten seconds are too short for a question | **For now, for Restart**, with C1. The real flow works: question, `unsaved` at nine seconds, "Save", restart, `ready`, task saved | a third interim answer, `asking`: it stops the timer and keeps `preparing` and the token; then `ready`, `unsaved` or `cancelled` ends it, or 10 minutes pass. Accept `asking` for `restart` and `quit`, never for `tray`. For `quit` the app stays open meanwhile and really quits afterwards |
| 2. "Update now" during a quiet security download | **Yes**: disabled with its reason, no dead click | `restart()` also accepts `downloading` when the offer is a security update: `quiet` = false, `thenRestart` = true, the download goes on |
| 3. `failed` does not say what failed or who asked | **Yes.** A check that fails while an offer is known would be called "The download stopped", but no button leads there today. The announcement guesses from the last click | two fields in `error`: `during: "check" \| "download"` and `byHand: boolean`. The core knows both already |
| 4. No words for `metered` | the plain "available" is not wrong, but the student wonders why it did not come by itself | nothing in Rust. Proposed line in the popover and in Settings: **"This connection may cost money, so Tabula waits for you."** / **"Toto pripojenie môže byť spoplatnené, preto Tabula čaká na vás."** |

## 5. The Settings page

**A page is right.** The drawing shows Settings → Updates as a page with a way back to "Settings", and a popover has no room for more. Its style is that of the drawing: one card of rows. Everything the popover offered works: theme, transparency, language, tracking of absences with Undo, and Ctrl/Cmd+comma. The language drop-down is the system's, as before.

**For the owner, not seen in a drawing yet**

1. The page "Settings" itself: five rows, Appearance, Transparency, Language, Track absences, Updates.
2. The page "What's new".
3. The question "Save what you were writing?" with Keep editing, Don't save, Save.
4. The sentence behind "What this means".
5. The popover of a security update (button "Update now", no "Later").
6. The failures without a drawing: wrong date, a check that failed, installation failed, stopped by security software, update by hand.
7. In small windows the security line is only its first sentence; the rest moves to the popover.
8. The Slovak footer words.

## 6. What was checked

| Check | Result |
|---|---|
| 22 states, by the app's own listener with statuses made from the real one; two states with the back-end's fake | right words, dot, buttons and link in each; quiet download and "hidden" show nothing |
| Nothing moves | settings, trash, countdown, subject list and title keep their exact places in all states without a security line |
| Popover | above the countdown; focus on itself, Tab stays inside, Escape closes and returns; no ring after a real mouse click |
| Security line | the page starts below it at 1440, 1024, 720, 480 and 360 px; covers nothing, no sideways scrolling; first stop of F6 |
| Switches | daily off: automatic off, disabled, reason shown, a click sends nothing |
| Channel | the choice is sent and shown; the change itself is the back-end's, tested in step 1 |
| Settings line | all states of a check, "No news since …", failures, waiting |
| Toast | F6 reaches it, it waits while focused, Escape closes, `update_seen` follows |
| Sidebar closed | dot on the button, and the words in its name |
| Contrast, four variants | all text at least 4.5:1. Dot 3.6 to 5.7:1, 2.8:1 on the pressed line in dark: accepted, words beside it |
| Not by colour alone | sign and words always |
| Reduced motion | by source and unit test: steps of 10 %, no spin |
| Typing | nothing new for two seconds after the last key (by source) |
| Code | Svelte 5 used correctly. The listeners belong to one object that lives as long as the window, so nothing piles up. No polling. The language is sent at the start and again after a change (seen). Nothing under `src-tauri` or `lib/bindings`, and `commands.ts`, changed |

**Gates:** frontend passed (41 tests), Rust for the app passed (125, 1 ignored). The full render check was not run, as agreed.

**App starts: four**, each on the second screen and through the debug protocol only. No process of mine is left. No built program disappeared.

## 7. Not checked

A screen reader; macOS; the real updater; the other ten languages; the look of the drawings at 1024 beyond the implementer's pairs; my larger pictures were judged on contact sheets, three pairs at full size.

## 8. Reviewed content

SHA-256 over `<blob>  <path>`, sorted by path, of all changed and new files under `apps/desktop`: `d498cd5725967ef72f5ad29e945c3383a372e4e24b454a7ae6220d25ed334649`.

## 9. Re-review (same night)

**FINAL VERDICT: PASS.** C1 to C5 and S1 to S8 are fixed.

| # | Status | Evidence |
|---|---|---|
| C1 | **RESOLVED** | "Don't save" chosen late, then a new text typed and a new request: the question comes again, and after the wait the answer is `unsaved`. The choice counts for the forms that were open, for one request, for two seconds at most; the request after that asks again |
| C2 | **RESOLVED** in the interface | `tray`: `unsaved` at once, no question. Late answer to `quit`: the window is told to close, `update_restart` is not sent. In time: the answer goes to the back-end as before |
| C3 | **RESOLVED** | each popover carries its own title as name, for example "Downloading Tabula 1.4.0"; "Security update" only for one |
| C4 | **RESOLVED** | a whole download on the Settings page says "Downloading Tabula 1.4.0" and "Update ready", each once; a failure is said once; a check says that it runs and how it ended |
| C5 | **RESOLVED** | after using quick add, Escape and deleting the last task, Ctrl+Z brings the task back; adding a task and Ctrl+Z takes it away again |
| S1 to S8 | **RESOLVED** | no "still finishing something" while the question is open; the metered sentence in popover and Settings, in English and Slovak; "Update now" in Settings; the time is renewed every minute (by source); an error when the status cannot be read; the question is described (by source); "What this means" is folded again |
| Slovak footer words | **RESOLVED** | "Inštalácia neskôr", "Neaktualizované", "Ručná inštalácia": none is cut at 1440 or at 1024 |

**Is the undo rule right?** Yes. Ctrl+Z in a field that still holds what was typed belongs to the field, as in every program. Who deletes the last task and then types in quick add undoes the typing first; the task comes back through Undo in the toast, or with Ctrl+Z after leaving the field. One corner remains (note, not a condition): who types in quick add, **erases it by hand**, presses Escape and then deletes the last task gets nothing from Ctrl+Z, because the empty field still counts as typed. Forgetting the field on Escape would close it.

**What step 3 must do for `quit`.** The interface can only close the window, and with the tray icon on that merely hides it, so the update would not be installed.

1. The back-end remembers that the student wanted to quit, not only that the window closed.
2. With the interim answer `asking` (section 4) no late answer is needed for `quit`: `ready` installs and really ends the app, `cancelled` keeps it open and forgets the wish.
3. If the question is not answered at all, the app stays open; it must not end with an unsaved form.
4. Until then a late "Save" or "Don't save" needs its own command that ends the app, instead of closing the window.

**Gates:** frontend passed (45 tests), Rust for the app passed (125, 1 ignored). The full render check was not run, as agreed.

**App starts: two.** No process of mine is left, and no built program disappeared. Closing the window was counted, not carried out.

Reviewed content, computed as in section 8: `464421dc85fba514a585f081d26835a299f7507254e7c85bef3f2d826a70bbbb`.
