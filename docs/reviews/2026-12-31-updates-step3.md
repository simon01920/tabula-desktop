# Review: automatic updates, build step 3

Date: 2026-12-31. Reviewer: independent gate. Reviewed: the uncommitted work in the feature/updates worktree (branch `feature/updates-3`) over `624b1e7`, against [UPDATES.md](../specs/UPDATES.md) §5.3 to §5.7. The app was not started, no installer and no guard was run, the CI workflow was not started, nothing was staged.

## Verdict: PASS WITH CONDITIONS

The design holds: only a verified file reaches the installer, the backup comes first, no path asks for administrator rights, and the marks are read under the lock. **B1 to B3 must be repaired before the merge. No release before the CI run and the manual checks below:** an installation has never really happened.

Paths are relative to `apps/desktop/src-tauri/src/`. Three new tests in `updates/tests/review3.rs` show defects; they fail today and are marked `ignore`.

## Must be fixed before the merge

**B1. An installer that Windows refuses at the next start makes the app fall over** (`updates/mod.rs`, `open` → `install_at_once(NextStart)` → `install`; `updates/system.rs`, `reopen` → `show(true)`; `lib.rs`, `HANDS.tray`; `tray.rs`, `create`). This occasion runs inside `updates::open`, before `app.manage(AppState)`. If the installer cannot be started, for example because security software blocks it, `reopen` calls `tray::create`, whose first line is `app.state::<AppState>()`. Tauri panics there ("state() called before manage()"). `is_enabled()` is always true, so nothing prevents it. The mark "installing" is still on disk, so for three minutes every click only says "Tabula is being updated"; after that the failure is counted, and the next plain start can do the same again. Only the second failure ends it. Data is safe, the student is without the app. If it did not panic, `run` would create a **second icon** a moment later. (Found by reading; the doubles of the tests have no tray, so no test can see it.)
*Fix:* `close` and `reopen` touch window, tray and store only when there is an `AppState`. Remove the mark before anything that can fail. While at it, this second place must ask `tray_wanted` after the merge with `feature/shell`, as the tray review requires.

**B2. Text typed after "ready" can be lost** (`updates/mod.rs`, `install`; interface). After the page has answered `ready`, up to 6 seconds of asking for the manifest, the backup and up to 5 seconds for the guard follow. In that time the window is still usable; nothing makes it inert. What is typed into a new form then goes with the window. *Fix:* the page is `inert` while the state is `preparing` and it has answered `ready`. For notes, later: batches are refused once the store is closed, so the same rule is needed there.

**B3. The interface must adopt `asking` in the same merge** (`apps/desktop/src/lib/updates/prepare.ts`). Nothing breaks when compiling, and Restart works as before. But quit with the tray on does not: the page asks its question in a closed window and answers `unsaved` after nine seconds. Nobody sees the question, and Tabula does not quit. Its late way out, closing the window, only hides it. See S2 for the half that Rust can do.

## Should be fixed

- **S1. No guard, no file** (`updates/core.rs`, `install_failed`). When the guard cannot start, the answer is `blocked`, and that code throws the verified file away and holds the version for a week. The file was not at fault. It also happens without any security software: a guard of an attempt that was just given up still runs for up to a minute, and its program file cannot be overwritten. *Fix:* only a missing or changed installer may lead there; the guard needs a case of its own. Test: `a_guard_that_does_not_start_leaves_the_verified_file`.
- **S2. Quit that is stopped shows nothing** (`updates/mod.rs`, `prepared`). Only `asking` brings the window. After `unsaved` for a quit, the student has clicked "Quit" and sees no reaction. *Fix:* show the window for that too. Test: `a_quit_that_something_unsaved_stops_shows_the_window`.
- **S3. A second start goes round the recovery mode** (`updates/mod.rs`, `begin_late`). The recovery mode holds the lock but not the single-instance lock. A second click waits five seconds for the lock and then **starts normally without it**. The version that crashes then runs beside the dialog, and the dialog may copy its open database files as "backup" and have the installer close it by force. *Fix:* without the lock, end quietly, or say that Tabula is already open; go on without it only when the lock file itself cannot be used.
- **S4. Hidden for ever** (`updates/start.rs`, `begin`). The mark of a tray installation makes every start of the new version hidden until one is healthy, however old it is. If the new version was not started by the installer, or was ended within its first minute, the student's click days later opens no window. *Fix:* hidden only while the mark is a few minutes old. Test: `only_the_start_after_the_installation_is_hidden`.
- **S5. The tray menu acts twice after a failed installation** (`tray.rs`, `create`). Tauri adds the menu handler to a global list and does not take it out with the icon. After `reopen` each click runs twice, and a second thread may look after the same menu. Harmless for most items, but it grows. Register the handler once.
- **S6. macOS** (`updates/system.rs`, `leave`). `request_restart` needs the running event loop. In the recovery mode there is none, and at the next start it does not run yet. In recovery a successful swap is then reported as "The update didn't work". Not tried by anybody.
- **S7. The workflow's cache** (`.github/workflows/update-install.yml`). `rust-cache` stores what this job built with `dev-switches`, and other workflows of the branch may read it. Set `save-if: false`. The release job should use no cache at all.

## The questions

| # | Answer |
|---|---|
| 1 Elevation | **None expected.** For `currentUser` the template sets `RequestExecutionLevel user`, so the installer asks for nothing. The plugin calls `ShellExecuteW` with "open", never "runas". `/S` shows nothing, `/P` only progress, `/UPDATE` skips the web view installation and the shortcuts and refuses downgrades, `/R` starts the app as the user. A test fixes `installMode`, the web view mode and `minimumWebview2Version`. A copy put into Program Files by hand is not replaced: the update installs beside it, under the user's folder, without a prompt. An app that was itself started as administrator passes its rights on; then the temporary file could be exchanged by a program with fewer rights. Rare; the app should not install in that case |
| 2 Hand-over | **Closed.** Read once into memory, verified, and the same memory goes to the plugin, which verifies again, writes it to a new randomly named folder of the user and starts it. Only a program of the same user could step in between. The options are fixed words; nothing from the network or the command line gets in. Windows' own signature is not checked; add that when signing exists |
| 3 Before installing | Save in progress: waits up to 10 s, else `busy`. Backup fails: no installation. Store closed under its lock. Sync and import do not exist yet: **they must join this rule when they come.** Unsaved text: see B2, B3 |
| 4 Occasions | Restart: right. Quit: right once B3 and S2 are done. Tray: closed for 30 minutes, no lesson within 15, no reminder within 10, once a day; opening the window stops it up to the last moment; reminders are handed over first; the icon goes before the installer starts, and the new process neither shows a window nor takes the focus. Next start: see B1 |
| 5 Marks | Lock before marks. The new version is exempt from its own mark. A shutdown counts as an orderly end, because the framework turns the end of a Windows session into its exit event; power loss counts only before the start is healthy, and only twice in a row. Impatient clicks count as nothing |
| 6 Guard | One attempt, limits everywhere (about 17 minutes at most), no loop, no second copy beyond the single-instance lock. It ends by itself; its one file, always with the same name, goes at the next healthy start |
| 7 Recovery | Dialog before web view and database; the same checks as always, only without the stage. 13 languages. "Start anyway" as a new process is safe: it lowers the count by one, so a further crash brings the dialog back. Without a web view runtime: only the CI run can tell. S3 remains |
| 8 Accumulation | Icon: removed for good before the installer, nothing holds it any more (tested). Same program path, notification identity and uninstall entry. The plugin's temporary folders and the guard file go at the next healthy start. No start-up entry. S5 remains |
| 9 Test access | **Absent from the release library** (built and searched: neither `update-site.json` nor `127.0.0.1`). Workflow: started by hand only, reads only, no secrets, keys made in the job, nothing uploaded, harmless in a fork. S7 |
| 10 Bindings | New members only; type check passes; the capability test is exact and unchanged |

**A design without a copied program?** The copy lies in the app's data folder, not in the temporary one, and has the same content as the installed program. Security software may still dislike it, and then no silent installation takes place, which is the safe side. One alternative deserves a trial after the CI run: a one-time task of the Windows task scheduler under a fixed name that starts the **installed** program after four minutes and is deleted at the next healthy start. It needs no copy and no waiting process, but creating tasks is watched too. Keep the guard until both have been measured. The installer in the temporary folder comes from the plugin and stays the likelier cause of an alarm; only signing helps there.

## The author's points to confirm

Six were announced; the request named these five.

1. *The guard also covers next start and recovery:* **yes**, both end the process.
2. *Its last resort is a dialog, not a notice:* **yes.** Nothing is left to run at that point, and a notice could be missed. It is the only window that opens by itself; put it into UPDATES §6.
3. *A page silent on quit ends the app without installing:* **yes.** Quitting must always work.
4. *Scroll position is not restored:* **yes for now**; correct §5.3, step 6.
5. *"Start anyway" starts a new process:* **yes**, see 7.

## Before any real release

**The CI run must prove:** all scenarios of tests 9, 11 and 13; that an installer which Windows **refuses to start** at the next start leaves a working app (B1; add it, today's scenario only has one that starts and does nothing); that the app is not opened hidden later (S4); how long an installation takes; the dialog without a web view runtime; that no `…-updater-…` folder and no guard file is left after two healthy starts.

**The CI run cannot prove:**
- *No administrator prompt.* The hosted runner works as administrator without prompts. Needed: a virtual machine with an ordinary Windows account and default settings.
- What security software does with guard and installer: a virtual machine with Defender at its defaults, and one with the product that removed builds before.
- Sign-out and shutdown during the first minute of a hidden start.
- ARM64 and macOS: nothing has run there.

## Gates

| Gate | Result |
|---|---|
| `rust`, scope core, store, desktop | passed: **435 passed, 0 failed, 7 ignored** (10 with the three new tests) |
| `frontend` | passed, 50 tests |
| `licences`, `secrets` | passed |
| Installation tests repeated, 1 to 32 threads | 72 runs, no failure |
| Release profile, library | compiles |

# Re-review, 2026-12-31

Reviewed: the repaired, uncommitted work over `624b1e7`. The app was not started, no installer, guard or workflow was run, nothing was staged.

## Final verdict: PASS WITH CONDITIONS

One small repair before the merge (C1). "Before any real release" above stays in force, with one rule more (C2).

| Finding | Result |
|---|---|
| B1 refused installer at the next start | **Confirmed.** `close` and `reopen` do nothing without an `AppState`; the mark goes before anything is opened again; the start counts again. Both tests cover it |
| B2 text after "ready" | **Mostly**, see C1 |
| B3 `asking` | **Confirmed.** Said at once, no late answers left; "Save" with another form still unsaved answers `cancelled` |
| S1, S2, S4 | **Confirmed**, with the three tests of this review. A refused installer keeps its file; the second refusal leads to `manual` |
| S3 second start during recovery | **Confirmed.** It ends quietly after 5 seconds; only an unusable folder lets the app start without the lock |
| S5 one menu handler | **Confirmed** by reading and a source check |
| S6 macOS | **Plausible**, `restart()` does not need the event loop. Untested |
| S7 cache | **Confirmed.** No build cache left |

**C1. The block has a gap: an open dialog and an input method** (`apps/desktop/src/lib/updates/updates.svelte.ts`, `lock`). What was checked:

| Way in | Blocked? |
|---|---|
| Keyboard, pointer, paste, drop | yes, everywhere, in the capture phase |
| Page outside dialogs, also for assistive technology | yes, `inert` |
| Field in an **open dialog** that is still empty | not fully. The code itself says that `inert` does not reach it. `beforeinput` cannot be refused while an input method composes (Japanese, Chinese, dictation), and assistive technology can set a value without any of the listed events |
| Getting stuck | no way found: every end of `preparing` sends a new status, and a failed answer releases the block too. The order of events makes a late "ready" harmless |
| Focus | lost: `inert` takes it away and nothing gives it back when the installation does not take place |
| Visible, announced | only as the line in the sidebar foot; a screen reader hears nothing (`spokenOf` has no words for `preparing`). Announce "Preparing the update" once |

*Fix, a few lines in `lock`:* remember the focused element and `blur()` it, which also ends a composition; set `inert` on every open dialog too; on release take both back and return the focus. *Order:* blur first, then ask `drafts()` once more, then answer `ready`; otherwise the last word of a composition is missed.
*Test still owed:* one in a real page (the render check with `TABULA_UPDATE_FAKE=ready`, by whoever may start the app): open a dialog, start the preparation, try key, click, paste and drop, see that nothing arrives; let it fail, see that typing works again in the same field.

## The two questions

**An app started as administrator: worth a rule, before the first release (C2).** With the same account the installer inherits the rights and writes to the right folders, but its file lies in a temporary folder that ordinary programs of that user can write to, so one of them could gain administrator rights. With another administrator's password the app runs as that person: the update lands in that person's folders, and the student's copy stays old. *Rule:* a Tabula with administrator rights never starts an installer, on no occasion, the recovery mode included; it says "Start Tabula normally to update." *How, without `unsafe`:* try to open `HKLM\SOFTWARE` for writing through `windows-registry`; if that works, the rights are there. Nothing is written.

**Contract for the notes editor:**

> When the preparation begins, and before `drafts()` is asked, the editor ends a running composition, closes its batch and waits for Rust to acknowledge every batch; until then, or if one fails, it reports itself in `drafts()`, so that `ready` is never sent. From the moment `updates.isLeaving` becomes true until it is false again the editor is not editable and accepts no change from any source (keys, input method, paste, drop, timers, remote changes), and afterwards it is editable again with the same selection.

Today `asked()` decides at once. It must therefore first wait for the editor, at most the ten seconds of the deadline; otherwise every running save would open the question "not saved".

## Replacement sentences for UPDATES.md

§5.3, step 6, the whole row:

> | 6 Remember the place | window position and size, whether it was maximised, and the open page. The scroll position is not restored |

§5.3, the guard, point 3:

> 3. That program does not start either: a system dialog, "Tabula could not be updated. Please install it again.", whose button opens the download page. A dialog and not a notice, because nothing of Tabula runs any more and a notice could be missed.

§6, "Never", the last sentence:

> Exceptions: the small progress window of an installation at the next start (5.3), the notice of 5.4, the guard's dialog when Tabula cannot be brought back (5.3), and the recovery dialog (5.7).

## Gates run again

`rust` 441 passed, 0 failed, 7 ignored; `frontend` passed, 52 tests; `licences` and `secrets` passed. Installation tests: 24 more runs with 1 to 32 threads, no failure.

# Re-review 2, 2026-12-31

By another reviewer. Reviewed: the uncommitted work over `624b1e7` after the repairs of C1 and C2. The app was not started; no installer, guard or workflow was run; nothing was staged.

## Verdict: PASS WITH CONDITIONS

**C1 and C2 are closed.** Nothing in the code stands in the way of the merge. Two small conditions are left: D1 before the merge, D2 before the first editor registers. "Must still be proven" below stays in force for any release.

## Findings, by weight

**D1. UPDATES.md §11 is out of date** (`docs/specs/UPDATES.md`, its last two points). The client exists (`updates/site.rs`, feature `dev-switches`), and §10 step 3 is written. Replace both points with:

> - **Built, never run:** installed test builds that talk to the server on `http://127.0.0.1`. With the feature `dev-switches` they read its address and keys from `update-site.json` in the app's data folder; a published build does not contain this. Only the workflow `update-install.yml` uses it, and it has not run yet.
> - Steps 4 and 5 of section 10 are not built.

**D2. An editor whose `isUnsaved` throws loses the question** (`apps/desktop/src/lib/updates/drafts.ts`, `unsaved`). The error passes through `drafts()` and `asked()`, so no answer is sent. The page stays held until the back-end stops waiting after ten seconds. Restart then says `busy`, but **a quit ends the app without the question**, and what was unsaved is gone. No editor is registered today, so nobody can be hit yet. *Fix:* an error there counts as unsaved. Test, marked `todo`: "an editor that cannot say whether it is unsaved counts as unsaved".

**Small, no condition:**

- **D3.** A dialog that opens *while* the page is held, as the late answer to an earlier click, is not `inert` (`hold.ts`, `take` looks once). Keys, pointer, paste and drop are still refused there; an input method and assistive technology are not. A few seconds, and a rare case.
- **D4.** The announcement can be missing the second time (`updates.svelte.ts`, `answer`): if an attempt ended without words, for example because the window was opened from the tray, the text in the live region is the same as before, and nothing is spoken.
- **D5.** Where every program has administrator rights (user account control switched off, or Windows' built-in administrator account), "Start Tabula normally" cannot be followed. The download page beside it is the way there. Mention this in the help.
- **D6.** The new part of the render check waits for the hold with 100 questions and no pause between them (`render-check.mjs`, "the page is held"); on a fast computer that may be too short. It also says "it is said once" but reads only the text, not how often it changed.

## C1: closed

| Question | Answer |
|---|---|
| Order | Every way to `ready` goes through one function, `Preparation.#close`: blur and `inert`, a tick for what the fields still had to say, the editors, `drafts()`, then `ready`. First question, "Don't save" and "Save" alike |
| Can it get stuck? | No way found, D2 included. Every status other than `preparing` releases it, also when the answer cannot be delivered. A late answer is refused by its token. The back-end stops waiting after 10 seconds, or 10 minutes while the student is asked |
| Reload | The new page starts free. A reload after `ready` therefore has an unlocked page for the last seconds, with nothing typed in it. F5 is refused while held |
| What `inert` covers | The page with its popovers, menus and toasts, because they lie inside it, and every open dialog with the popovers in it. Outside is only the tooltip, which takes no input. Exception: D3 |
| Focus | Returns to the same element. If that was removed, or the student is somewhere else by then, nothing is forced |
| Announcement | Set in one place, when `ready` is sent; the status `preparing` adds no words. There in all 13 languages. Exception: D4 |
| `flushSync` after "Don't save" | **Safe.** It runs from events only, never inside an effect. Without it the remembered element would be a button of the closing question. No unit test can show it; the render check should: after "Don't save" and a failed installation the focus is in the form |

**The editors.** With nobody registered, `settled` returns at once, as before. A registered editor is waited for nine seconds, one less than the deadline. A `settle` that throws or never ends leads to the question, and "Don't save" still lets the app go, after at most ten seconds more (new test).

**The render check, by reading.** It would catch a hold that lets things through: a key or inserted text would change the value, a click would close the dialog, and paste and drop must come back as refused. It also proves that the page was still held after the attempts, so they cannot pass by coming too late. It does not try a real input method, a field outside a dialog or an editor. **It has never run.**

## C2: closed

| Occasion | What stops it |
|---|---|
| Restart, on quit, idle in the tray, next start | With these rights the state is `manual` and never `ready`, and all four need `ready` or `scheduled`. Quitting still ends the app |
| Recovery mode | Asked before the offer and again before the installation; the dialog names the download page |
| All of them | `install` asks once more before it touches anything |

**How it is decided:** whether `HKLM\SOFTWARE` can be opened for writing. No `unsafe`, nothing is written. Windows' redirection of such writes exists only for 32-bit programs, which are not built.
- *Wrongly "administrator":* only where somebody has opened that key to ordinary users, and D5. The student then sees the reason and the download page; an installer started by hand works. Not a dead end.
- *Wrongly "ordinary":* only where administrators were denied that key. Then it is as before the rule.

**The real check now has a test:** `administrator_rights_are_seen_as_windows_sees_them` (`updates/tests/review3.rs`) compares it with the integrity level that Windows itself reports. Here it ran without these rights and both said "no". The other direction needs a runner with administrator rights; the ordinary Rust gate on a hosted Windows runner gives it. The workflow has a scenario of its own as well ("5.4 started as administrator").

## UPDATES.md

The three replacement sentences and the contract for the notes editor match word for word (compared by a program). The administrator rule (§5.4), the hold (§5.3) and the announcement (§6) are written. Missing: D1.

## Must still be proven before any real release

A real installation has never run.

1. The workflow `update-install.yml`: all scenarios, and the points listed in the first review.
2. The render check, above all "updates hold the page", by whoever may start the app; then once by hand with a real input method.
3. **CI cannot prove "no administrator prompt":** a virtual machine with an ordinary Windows account and default settings.
4. On that machine as well: Tabula started as administrator shows the message and installs nothing; started normally again, it installs what waited.
5. Security software against guard and installer: Defender at its defaults, and the product that removed builds before.
6. Sign-out and shutdown in the first minute of a hidden start.
7. ARM64 and macOS: nothing has run there.

## Gates

| Gate | Result |
|---|---|
| Rust: format, Clippy, tests | passed: 472 passed, 0 failed, 7 ignored (471 and the new one). The documentation tests ran as a second command, because the reviewer's time limit ended the first run there |
| Frontend: lint, check, tests, build | passed: 55 tests, and one `todo` (D2) |
| Installation and review tests repeated | 7 short runs with 1 to 32 threads, no failure |
| `licences`, `secrets` | not run again |

Tests added by this review: the one in `review3.rs`, and two at the end of `apps/desktop/tests/updates.test.ts`.

# Re-review 3 (merge), 2026-12-31

Reviewed: `03f08a8` (step 3), the merge `47e3509` with `feature/shell` at `8135bd1`, and two uncommitted files on top (`updates/tests.rs`, `render-check.mjs`). The app was started three times, only through `scripts/test-copy.mjs`; no installer and no workflow was run; nothing was staged.

## Verdict: PASS. The branch may be merged into `feature/shell`

Commit the two files first. **One condition, M1, before the next render check anywhere:** it is one line, and without it test runs go on filling the temporary folder. D1 and D2 of the last review are repaired. "Must still be proven before any real release" stays in force; of its list only the render check (point 2) has now run, not with a real input method.

## The merge

Compared with what Git makes by itself: three files had conflicts, and nothing was changed beside them but one comment. `feature/shell` has nothing newer, so merging back brings no conflict.

| Instruction (tray review, section 6, item 5) | Result |
|---|---|
| `tray_wanted` in both places | yes, `lib.rs` lines 30 and 168; no other call of `tray::create`; the old `is_enabled` of the tray is gone |
| `is_apart`, conditional single-instance plugin | in, with the test |
| `tray.rs` | the version of step 3 plus `tray_wanted` and its test |
| `watch.rs` | the version of step 3, `remove` before `exit(1)`, on its own thread |
| `HANDS.tray` with `false` on the main thread | cannot happen while an icon exists. The installation runs as a task of its own; the two occasions on the main thread (next start, recovery) come before there is an `AppState`, and then `close` and `reopen` do nothing |
| No icon in a test copy | right on every path. Menu items only exist with an icon; the icon after a failed installation asks `tray_wanted`; the recovery mode and the guard make none. A development build has no update site, so it has no marks, no recovery and no hidden start |
| Icon deleted on every orderly exit | Quit, also through a waiting update: Tauri's own clean-up, since nobody else holds the icon. Installation: removed before the installer starts, because the plugin ends the process without the exit event. The guard never had one. By reading: test copies have no icon, so **the deletion itself is still to be seen once in a normal build** (tray review, section 5, point 5) |

Nothing that is registered with Windows accumulates.

## M1. Folders left in the temporary folder: reproduced, cause found

Every copy that is closed while an update waits leaves its web view folder: 3 of 3 starts here, 33 to 80 MB each.

*Why there:* without an update the window is destroyed first, and its web view lets go. With one, `CloseRequested` is held back, and the app ends through `exit(0)` with the window still there. The web view's processes then end only after the app, so the app's own two seconds of trying cannot help. A killed copy is the same.

*Why the script does not clean up:* `end()` (`scripts/test-copy.mjs`, line 92) asks for 20 attempts, but **`rmSync` of this Node (24.4.0) does not wait between them**. On a folder with a file held for 3 seconds it gave up after 1 ms. `rm` of `node:fs/promises` with the same options waited and succeeded. For a real copy, right after `end()` had failed, it needed 0.6 seconds.

*Fix:* in `end()`, `await rm(…)` from `node:fs/promises`, same options. The same in `render-check.mjs` (last line, folder `tabula-recovered-…`, which nothing else ever clears) and `perf.mjs` line 182. The app needs no change: a real profile keeps its web view folder.

*Does it accumulate?* Yes, within a day: a later debug start with sample data removes only what is older than 24 hours.

## The two parts of the render check

Both were run here once more, alone: passed, code 0.

- **"updates hold the page": proves the lock.** After the attempts the page is still held, the value is unchanged, the dialog is still open although its Cancel button was clicked, and paste and drop came back as refused. After the failure the same field has the focus and takes text. Not covered: a real input method, a field outside a dialog, an editor.
- **"updates": proves the focus after "Don't save"**, with the real page, so the `flushSync` works. It also shows that the question stays open for more than ten seconds.
- The added reload is right: the draft belongs to the test and must not be asked about at the end.

**The kill:** acceptable as the last resort. That copy asked "not saved" in a window nobody answers, which is the right behaviour of the app. No icon can be left, only the folders of M1. But a kill should make the check fail: today it is a line that is easily missed, and it meant a mistake in the check.

## The flaky tests

- `a_newer_version_with_right_signatures…`: **the fix is right.** It waits for the announcement with exactly the revision that was read; it does not just sleep. It has no time limit, though: were the announcement ever lost, the test would hang instead of failing. Give it one, as `wait` has.
- `leaving_beta_keeps…`: did not fail again.
- **A third one of the same kind:** `nothing_unsaved_is_lost_and_the_update_waits` failed once in its first step (`Idle` instead of `Ready`), so the check itself did not get through. That was with 24 busy programs beside it. Probably a limit in `FAST`; `connect` is still 200 ms while `manifest` was raised to 1500. Raise it too. The app is not at fault.

All 84 updater tests, 45 times: 29 quiet runs and 12 runs three at a time passed; of 4 runs under the heavy load one failed, as described.

## Small

**M2.** `updates.svelte.ts`, `onUpdateChanged`: `#show` ignores a status that is older than the last one, `preparation.now` does not. The back-end tells a status after it has released its lock, so two threads can tell theirs in the wrong order; a late old one would free the page while the installation goes on. Microseconds, never seen. *Fix:* ignore older revisions there too.

## Gates

| Gate | Result |
|---|---|
| Rust: format, Clippy and tests of the app (`tabula-desktop`) | passed |
| Rust: the other crates | not run again; the merge does not touch them. Claimed: 474 passed in all, 7 ignored |
| Frontend: lint, tests | passed, 57 tests |
| Full render check, `licences`, `secrets` | not run again |

# Re-review 4 (second merge), 2026-12-31

Reviewed: the merge `92c4755` (page transition, Animations setting, note storage) and four uncommitted files on top (`state.rs`, `prepare.ts`, `updates.svelte.ts`, `updates.test.ts`). The app was not started; nothing was staged.

## Verdict: PASS

**The lead may commit the four files and merge the branch into `feature/shell`.** No conditions. While this review ran, `feature/shell` moved on to `b73c70c` (notes schema, documents). A trial merge has no conflict and touches none of the four files; run the gates once on the result. "Must still be proven before any real release" stays in force.

## 1. The conflicts

- `state.rs`: only the imports collided; both sides are complete. `UNTRANSLATED.md`: counted again by a program, 416 texts, 411 untranslated and 2 proposed: right. `render-check.mjs`: both parts are there, whole.
- **The hold and the copy of the old page cannot fight.** The copy lies inside `.app`, so it is held twice: by `.app` and by its own `inert`, which the hold never touches, because it looks only for open dialogs and the copy has none. Clearing the copy away replaces what is in `.outgoing` and changes neither `.app` nor the hold.
- A held page that changes its route stays held, since `.app` stays. The field that had the focus is then gone, and the focus is rightly not forced anywhere.

## 2. The two hidden clashes

**`drafts.ts`: right.** A real form can not be missed: the copy is made by `cloneNode`, and the real page always stays in `main`. What was typed into a page that the student has left is gone with that page, with or without a transition. No unit test is owed: it is one CSS selector, which needs a real page, and the render check proves it by putting such a form into the copy and expecting `ready`.

**`state.rs`: right, and enough for the hourly loop.** While the store is closed for an installation, `pause` has taken it away, and the records give an error. Everybody else who touches it:

| Who | In that window |
|---|---|
| Reminders, tray | ask for the records, get the error, and go on in the next round |
| Search, undo, changes, every note command | an error as the answer; nothing is written |
| An open note | its session outlives the closing; the editor may send the same operations again |
| `keep_notes`, and `maintain` while it still indexes | wait and look again |
| A daily backup that has already begun | goes on with its own read-only connection. If the installer ends the process, an unfinished file with its own name is left, never a half backup under a real name |

Nothing dies, panics or writes into the database. Two small things, no condition:

- **M3.** "Closed for good" is asked in two steps: is the store gone, then are the records all right (`keep_a_day_or_wait`, `maintain`, `keep_notes`). If the store is opened again exactly between the two, the loop ends until the next start. That needs a whole opening of the store between two neighbouring lines, so it is very unlikely. *Fix:* hold the store lock while asking both.
- **M4.** `tend_notes` counts a note as done when the store was closed under it (`Unwritten::Closed`), and `reopen` does not call `tend_soon`. After a failed installation the search text of such a note waits for the next change or start. *Fix:* call `self.editors.tend_soon()` in `reopen`.

## 3. M2: sound

A state older than the newest one heard is ignored; an equal one is not, and a failure of our own always counts. The numbers only grow while the program runs, and a page that is loaded again starts anew. The new test was run here against a copy without the fix: it failed, and it alone.

## 4. KI-42

500 ms is right: more than twice the old limit, and still below the 800 ms of a whole attempt, as the comment says. Keeping the entry open for two weeks is right too, since the cause of the third case is likely and not proven.

## Gates

| Gate | Result |
|---|---|
| Rust, all crates: format, Clippy, tests | passed: 548 passed, 0 failed, 11 ignored |
| Frontend: lint, check, tests, build | passed, 61 tests |
| Full render check, `licences`, `secrets` | not run here. The render check is the implementer's: 12 copies, all code 0 |

The interface was built anew for these gates, so the debug program in this worktree has to be built again before the next render check.
