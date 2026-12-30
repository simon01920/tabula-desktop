# QA review: no tray icon in test runs, and test copies that end cleanly

Date: 2026-12-31. Reviewer: independent Opus QA (wrote none of the reviewed content).

**VERDICT: REJECT, one small fix.** The part that protects the taskbar from test runs is sound: no test copy built from this source can create an icon, and only one runs at a time. But claim 2 is wrong: "Quit Tabula" still leaves the icon registered with Windows, it is only made invisible (B1). And the program that the render check would start today is an old one that does create an icon (B2).

## 1. Reviewed content

Uncommitted delta against `624b1e7`: `apps/desktop/src-tauri/src/{lib,tray,watch}.rs`, `scripts/test-copy.mjs`, `scripts/perf.mjs`, `docs/DEVELOPMENT.md`, and only the start and end of the app in `apps/desktop/tests/render-check.mjs`. `git diff -- apps/desktop/src-tauri scripts docs/DEVELOPMENT.md | git hash-object --stdin`: `97469a257340475bdb9ed6123735f004b7352144`; `test-copy.mjs`: `c4811e732113492b164495647bfbfe7796a2b91b`; `render-check.mjs`: `9b458e440d03feedf7cdfc6fbffa004858609b0b`.

The app was **not started** (by instruction). The tray findings come from the locked sources of tauri 2.13.1, tray-icon 0.27.0 and tauri-plugin-updater 2.14.1. The author's three starts were not repeated.

| Check | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy -p tabula-desktop --all-targets -- -D warnings` | clean |
| `cargo test -p tabula-desktop` | 132 passed, 1 ignored |
| `node --check` on the three scripts | clean; the scripts have no unit tests |
| `test-copy.mjs` with a stand-in program that has no window | see section 3 |

## 2. Findings

### Blocking

**B1. The icon is hidden, not removed** (`tray.rs`, `remove`; used at `lib.rs`, `RunEvent::Exit`, and in `watch.rs`). `set_visible(false)` in tray-icon 0.27.0 sends `NIM_MODIFY` with `NIS_HIDDEN` (`platform_impl/windows/mod.rs:72-85`). Only `Drop` sends `NIM_DELETE` (`:339`, `:669`). The author found the right cause: Tauri does the rest itself in `cleanup_before_exit` when the last reference goes, but the thread of `tray::create` holds one in `Items.icon` and never ends. That reference is still there, so the entry stays in the taskbar's list when the process ends, now out of sight. Each Quit, restart and watchdog exit leaves one, which is the kind of accumulation this change is meant to end. The comment "Takes the icon away" is therefore wrong.

*Fix:* the thread must not hold the icon. Keep an `AppHandle` in `Items` and ask `tray_by_id(ID)` when needed; no icon means there is nothing to show. Orderly exits then need no code of ours. For exits that Tauri does not see (the watchdog), use `remove_tray_by_id(ID)`, drop the result, and wait at most 2 s for the main loop. The uncommitted work on `feature/updates-3` already contains exactly this, with a test that nothing holds the icon. Take it from there instead of writing a second version; it also avoids a conflict later.

**B2. The built program is older than the source.** The render check starts `target/debug/tabula-desktop.exe`. That file is from before this change and lacks the text `tray: none in a test run`; the author's starts used another target folder. A render check now would create an icon and, because of B1's cause, leave it behind. The same holds for every other built copy in the worktrees.

*Fix:* rebuild first. Then make it impossible to forget: `start()` should refuse a program that does not contain that text, or one older than `src-tauri/src`.

### Should fix with it

- **S1. The exemption can hide a test copy** (`test-copy.mjs:19`). Every program under `.work/tryout` is ignored, but that folder is a whole worktree with its own scripts. A copy started by a script from there is a test copy and nobody would see it. `start()` should refuse a program under `.work/tryout`.
- **S2. An owner's copy elsewhere blocks the tests.** An installed Tabula, or one from another folder, counts as "another test copy": the script waits 10 minutes and fails. `DEVELOPMENT.md` says a test copy runs beside a normal one. That is true of the app, not of the script. Say so, or exempt the installed program too.
- **S3. Sample data is not enforced.** `start()` sets `TABULA_WINDOW_AT` but not `TABULA_FIXTURE`. Without a fixture the copy keeps the single-instance lock, so it would bring the owner's app forward or open the real profile. All present callers set it; assert it in `start()`.
- **S4. Temporary folders.** `end()` removes both folders of its copy, also after a kill, so nothing new accumulates. The old ones do not go by themselves yet: 725 were found, only one of them older than a day, 5 to 8 MB in the three measured. Once they are old enough, the next debug start deletes them all **before it opens its window**, which may outlast the 15 s that the render check waits. Clear them once by hand while no copy runs; after that, clearing after a day is enough.
- **S5. The document is wrong about a killed script.** It says the copy stays behind. Node on Windows puts its children in a job that ends with it: the stand-in was gone after the parent was killed, and after an uncaught exception. For the app this is a kill, harmless without an icon, but its temporary folders stay until they are a day old.
- **S6. `tauri dev`** ends the app at every rebuild. Without `TABULA_WINDOW_AT` each one leaves an icon. Add this to the paragraph on automated runs.

### Minor

- The app is closed with `CloseMainWindow` (a normal close message), not through the debug protocol as described. This is better: it works when the debug port never opens.
- `ps` ends with `exit 0`, so a missing cmdlet reads as "nothing found". Syntax errors and `throw` still fail. Acceptable for the two simple commands here.
- A failure inside `end()` in `finally` replaces the failed assertion that led there.
- The unit test of `tray_wanted` only repeats its one line. The protection is that `tray::create` has one caller; see section 4.

## 3. The questions

1. **No icon in a test run: yes, on every path of this source.** `tray::create` is called once, at start-up, behind `tray_wanted`. No setting creates it later, the watchdog and `app.restart()` start a new process that inherits the variable, installing an update is not built here, and the page has no permission for tray icons. This does **not** hold after merging `feature/updates-3`: see section 4.
2. **Removal: no, see B1.** Dropping the last reference is the documented and sufficient way; hiding is not. As to the exits: Quit, closing the window and `app.restart()` from the second-start check all pass `RunEvent::Exit`. A second start that hands over exits before `setup` and has no icon. A panic or a kill leaves the icon; that cannot be avoided for a kill. The updater plugin leaves through `cleanup_before_exit` and `exit(0)`, **without** `RunEvent::Exit`, so it is only right once no thread holds the icon.
3. **One copy at a time.**
   - *Recognition:* by process name on the whole PC, so a copy from any worktree counts; the path is used only for the exemption (S1).
   - *Race:* there is a real lock, a named pipe that only one process can own. The second script waited while the first held it and got it when the first ended. Windows releases it however the script ends. Old scripts do not know this lock.
   - *Ending:* asks again every 2 s, kills after 10 s, says so, and fails if the process is still there. Stand-in: killed and gone after 13 s.
   - *Debug port never opens:* the assertion after 15 s leads to the same ending.
   - *Ctrl+C:* simulated, the copy ends and the script exits with 130. A real Ctrl+C was not tried. A second Ctrl+C ends the script at once and the job takes the copy.
   - *Uncaught exception, killed Node:* the copy goes with the script (S5).
   - *Exit codes:* a kill or a code other than 0 is printed but does not fail the check. That is acceptable, provided somebody reads it.
   - *PowerShell part:* tried here with a match, no match, a process without a window and one that is gone: all right.
4. **No single-instance lock for sample data: safe.** The store and the web view data are named after the process, the updater is off in development builds and writes nothing, and reminders are simulated. Without the development switches `Dev` is empty, so `is_apart` is always false and a production build always has the lock.
5. **Nothing else registered per start:** confirmed for runs with a fixture, clock or zone.

## 4. What each worktree needs

"Six files" means `apps/desktop/src-tauri/src/lib.rs`, `tray.rs`, `watch.rs` (same folder), `apps/desktop/tests/render-check.mjs`, `scripts/perf.mjs` and the new `scripts/test-copy.mjs`. A rebuild must follow in each. Merging the fixed `feature/shell` is safer than copying.

| Worktree | Needs |
|---|---|
| main checkout, `feature/shell` | B1, then a rebuild of `target/debug`; `target/perf` before a measurement |
| `.work/wt-editor`, `feature/notes` | all six; none is changed there, so they can be taken as they are |
| `.work/wt-notes-store`, `feature/notes-store` | the same |
| `agent-ae03…`, `feature/updates-3` | the two scripts and `test-copy.mjs` as they are. `lib.rs`, `tray.rs` and `watch.rs` have large uncommitted changes: **merge by hand**. It has a **second place that creates the icon** (`HANDS.tray` in `lib.rs`, after an installation that failed), which must also ask `tray_wanted`. `installed-update.mjs` starts the app itself but refuses to run outside a hosted runner |
| `.work/tryout`, the owner's copy | the fixed `tray.rs`, `lib.rs` and `watch.rs` and a rebuild, after the owner has quit it. No script may be run from there |
| `agent-a864…`, `feature/edit-commands-2`; `.work/wt-launch`, `feature/launch` | already merged: start nothing there. The first does not even know `TABULA_WINDOW_AT` |
| `.work/verify-main`; the copy `.work/qa-views` | old programs: start nothing there |

## 5. Before the lead releases app starts

1. B1 is fixed and reviewed; S1 and S3 are asserted in `start()`.
2. Each worktree that is to start the app has the changes of section 4 **and a new build**. Until then no agent runs the old `render-check.mjs` or `perf.mjs` anywhere.
3. The old temporary folders are cleared (S4).
4. One supervised render check in the main checkout: stderr says `tray: none in a test run`, every copy ends with code 0, no "killed" line, and afterwards no `tabula-desktop` process other than the owner's and no new `tabula-fixture-*` or `tabula-webview-*` folder.
5. Then one start of a normal build, ended with "Quit Tabula", to see that the icon is really gone. A hidden leftover cannot be seen in the taskbar, so look for `NIM_DELETE` being reached (a trace line for this one run is enough), not only at the screen.

## 6. Re-review, 2026-12-31

**FINAL VERDICT: PASS** for the code. B1 and B2 are fixed. App starts are released step by step, as listed below; the first real run and one real Quit are still to be seen.

Same base and scope. The diff as in section 1 now hashes to `b5735b98fe77fd0c1e010e49d1d4ff3266f1e59d`, `test-copy.mjs` to `e0a333eb430089fb348d9ec3542ee5e20db8a664`; `render-check.mjs` is unchanged. The app was again not started by the reviewer. `cargo fmt --check` and clippy (all targets) clean; `cargo test -p tabula-desktop`: 133 passed, 1 ignored; `node --check` clean on the three scripts.

### B1: fixed

The tray thread keeps an `AppHandle` and looks the icon up for the moment of each change. What is left is the one reference in Tauri's resource table.

- **It really deletes the entry.** In tauri 2.13.1 the last reference sends the inner icon to the main loop, and its `Drop` in tray-icon 0.27.0 calls `NIM_DELETE`. On the main thread this happens at once. `remove()` takes the reference out of the table with `remove_tray_by_id`, drops it, and then queues its own answer behind it, so the answer comes after the deletion.
- **Every orderly exit reaches it.** Quit, closing the window when that quits, and `app.restart()` from the second-start check pass Tauri's `cleanup_before_exit`, which empties the table; no code of ours is needed. The watchdog, which leaves with `exit(1)`, calls `remove()` first and waits at most 2 s. A second start that hands over never had an icon. **Quitting for an update does not exist in this checkout** (installing is not built here); the plugin's way out also runs `cleanup_before_exit`.
- **Still leaves an icon:** a kill, a crash, a main loop that hangs for more than 2 s, and an exit in the milliseconds in which the thread is just changing the text. All acceptable.
- **Creation:** one call, behind `tray_wanted`.
- The test looks for names in the source text. It is a reminder, not proof; the proof is step 3 below.

`remove()` must not be called on the main thread while an icon exists: it would wait its 2 s for itself. The watchdog has its own thread, so it is right here.

### B2 and the script: fixed

`target/debug` was rebuilt and passes the script's own check, which was run on it without starting it. The four refusals (owner's copy, no fixture, a build without this change, a build older than a listed file) and a listed file that is gone were tried here with stand-in files: each refuses before anything is started. Cargo's list also holds the built interface, but **not its Svelte sources**, so a changed view without a new `pnpm build` is not noticed. That cannot bring an icon back.

The author's tests are throw-away files in the ignored `.work` folder, not in the repository. **Do not run the old refusal test again:** its case "before the fix" expected the old program and would now start the app and kill it. A small committed test of the refusals, with stand-in files, would be better. Not a condition.

`end()` removes both folders of its copy, as before. S1, S3, S5 and S6 are done; S2 is documented.

### The clean-up command

It deletes only what is ours. Tried in a stand-in folder: names must be exactly `tabula-webview-` or `tabula-fixture-` and digits, only folders, only at the top of the temporary folder; near misses, files and `tabula-reload-…` stayed. While any `tabula-desktop` runs it does nothing, **without saying so**. The owner's try-out copy was running during this review, so he must quit it first. It is for PowerShell, not `cmd`. Do not run it while `cargo test` runs: the test program has another name, so the guard does not see it. A web view that is just closing may hold a file; the command then prints an error, and running it again is enough.

### Releasing app starts, in this order

"Four files" means `lib.rs`, `tray.rs`, `watch.rs` in `apps/desktop/src-tauri/src` and `docs/DEVELOPMENT.md`. "Three scripts" means `apps/desktop/tests/render-check.mjs`, `scripts/perf.mjs` and the new `scripts/test-copy.mjs`.

1. **Main checkout:** commit exactly the four files and three scripts, with this report. `Frame.svelte`, `entrance.ts`, `logic.test.ts` and the other documents stay out.
2. The owner quits his copy; run the clean-up command once.
3. **Main checkout, supervised.** The present build was made after the unfinished edit of `Frame.svelte`, so a view that fails may be due to that. Run `render-check.mjs` once: `tray: none in a test run`, code 0 for every copy, no "killed", and afterwards no process and no new folder. Then start a normal build once and end it with "Quit Tabula", with a trace of the deletion (section 5, point 5). **Only then go on.**
4. **`.work/wt-editor` (`feature/notes`) and `.work/wt-notes-store` (`feature/notes-store`):** merge `feature/shell`. None of the seven files is changed there, so no conflict is expected in them. Then `pnpm tauri build --debug --no-bundle`; the script refuses until that is done.
5. **`feature/updates-3`:** commit the work there, then merge `feature/shell`. The three scripts come in unchanged. By hand:
   - `tray.rs`: keep its version, replace `is_enabled` with `tray_wanted` and its test.
   - `lib.rs`: take `is_apart` and the conditional single-instance plugin, and ask `tray::tray_wanted(is_test_window())` in **both** places that create the icon: at start-up **and in `HANDS.tray`**. A search for `is_enabled` must then find nothing.
   - `watch.rs`: keep its version, the `remove` call is the same. `docs/DEVELOPMENT.md`: join both.
   - Make sure that `HANDS.tray` with `false` never runs on the main thread while an icon exists.
   - Build, run the Rust tests, and have this merge reviewed before the first start.
6. **`.work/tryout`:** with the owner's copy closed, move it to the new `feature/shell` and build. No script runs from there.
7. **`agent-a864…`, `.work/wt-launch`, `.work/verify-main`, `.work/qa-views`:** no app starts. Their old scripts neither know the lock nor refuse anything; remove these folders when nobody needs them.

Until a worktree has done its step, nobody runs the old `render-check.mjs` or `perf.mjs` in it.
