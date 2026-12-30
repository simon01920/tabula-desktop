# QA review: reminder delivery in the app (M2, workstream P4)

Date: 2026-12-30. Reviewer: independent Opus QA. Uncommitted changes over `fb348e2`: `src/reminders/`, the hooks in `lib.rs` and `state.rs`, two dependencies, the read-only command `reminder_status`. Class: critical (security, student data shown outside the app).

## Verdict: PASS for merging. Not ready to ship to students yet

I found no blocking fault. The link that a click uses gives nothing to other programs, the plan and the system's list stayed equal in every test, and sample data never reached Windows. Before the first command that **writes** data, S1 is needed; before reminders reach students, S2 and S3.

## 1. Security: the link

**What is registered.** For the current user only, at the first run with reminders on, and only by a run on real data:

| Key | Content |
|---|---|
| `Software\Classes\<identity>` | URL scheme, command `"<program>" "%1"` |
| `Software\Classes\AppUserModelId\<identity>` | the display name, only if no installer shortcut exists |

The identity is `sk.simondev.tabula.desktop`, or the same with `.dev` in debug and measuring builds. The scheme is therefore not the `tabula://` that sign-in will use.

**What another program or web page can do with it: start Tabula or bring its window to the front. Nothing else.** No code reads the text of the link. The app reads no command line at all: the single-instance callback ignores its arguments, and a first start does not look at them. No note is opened, no command runs, no path is used.

**Abuse cases tried** against a running sample-data build, each as a second start with the exact command line that Windows would build:

| Case | Result |
|---|---|
| an ordinary reminder link; an unknown one | window to the front, second process ends |
| a quote that closes the argument, followed by `--remote-debugging-port` and a data folder | the same |
| encoded quotes and spaces; an unclosed quote with `..\..\` | the same |
| 30,000 characters | the same |
| `%00`, a vertical bar and a program name (the bar separated arguments in older plugin versions) | the same |
| `javascript:` and a network path behind the scheme; `--help` | the same |
| 40 links within a second | first app alive, no process left over, no restart by the watchdog |

I tested the command line, **not** a real click and not a link in a browser.

**What the web view gained:** one command, `reminder_status`, without arguments. The capability file, the build list and the handler grew by exactly this name. It can start one planning run when Windows' answer has changed; it cannot switch, cancel or schedule. Its answer holds the next title, which the page can already read through `today`.

**Remarks**
- The comment "it cannot belong to another program" is wrong. Any program of the same user can write this key. It would learn item IDs and times, no titles. Correct the comment.
- If the program path cannot be read, an **empty** command is registered. Return an error instead.

## 2. Lost or wrong reminders

My own tests, on the `secondary` fixture with 80 more tasks, against the simulated system. "Differs" compares what the system showed in each step with a fresh plan of the core.

| Case | Result |
|---|---|
| 12 days in 7-minute steps from three starts (October, autumn change, spring change), with and without quiet lessons and quiet hours, with random renaming, finishing and reopening: 12 runs, 412 reminders | **0 steps differ, 0 doubled** |
| 20 days with planning only when the app itself finds it due: 21 runs, 5,760 looks | the next 12 days always equal a fresh plan |
| 700 tasks, app running, 13 days | 660 came, 0 missing, 0 doubled |
| 700 tasks, app closed | 299 held and 401 reported as left out; **reminders end on day 6**, see S4 |
| Clock set back by an hour after a reminder came | it comes a second time at its hour. Acceptable; the clock says so |
| Task moved to later the same day after its reminder came | the new one is planned; **the old toast stays in the notification centre** with the old time, see S5 |
| App closed for 15 days | all 19 planned reminders came, the last toast on day 13 at 17:00, then silence. On opening, planning goes on at once. The app does **not** list what came meanwhile |

The author's tests for a lesson with quiet, quiet hours, zone changes and the first-toast rule are sound: they check instants, not only counts. 37 tests pass, 1 is by hand; Clippy and format are clean, in a fresh copy of the last commit with these changes.

## 3. "Every future write must call `data_changed()`"

**There is no guarantee, only a comment.** Today nothing writes, so nothing is wrong. But `AppState::store()` gives any code of the crate the store itself, and a forgotten call would stay unnoticed: reminders would be right again only at midnight or the next start. The `expect(dead_code)` helps no further than the first caller.

**Fix (S1):** make the store private to `state.rs` and offer one function, `change(…)`, that writes, reloads the data and calls `data_changed()`. Everything else gets read access only. Then a write without the call does not compile. Restore and import go through it too.

## 4. Sample data never reaches the system

- **By reading:** one place chooses the real system. It requires that this is no test build and that no fixture, no set clock and no set zone is given. A release build ignores the switches altogether.
- **By running:** with a release build with switches, on the fixture, I read Windows' own lists before, during and after for the release, debug and test identities: 0 waiting, 0 shown, both app identities still unknown to Windows, no scheme in the registry.
- **Not run:** a set clock or zone **without** a fixture, because that opens the real profile. The unit test covers it.
- Remark: a set clock that is not a number counts as not set. The run is then an ordinary real one.

## 5. Privacy

Titles of tasks and exams, room and subject can appear on the lock screen, and Windows keeps shown toasts as readable text in the user's own notification database. The texts contain no grades, notes or bring lists.

**S2: "Hide titles" and a switch for this computer must exist before reminders ship.** Reasons: the app counts reminders as on as soon as **any** rule is enabled. A student who brings data over from the phone would get homework titles on the lock screen of a family or school computer without having been asked. Until both exist, reminders should stay off on a new computer until the student switches them on.

Sign-out: `cancel_all()` works, but the running thread plans again within 5 seconds as long as the data is loaded. The comment says so. Add a "stopped" state before sign-out is built, rather than relying on the order (S6).

## 6. Dependencies and cost

| | |
|---|---|
| `windows` 0.62, `windows-registry` 0.6 | MIT or Apache-2.0. `windows` was already in the tree; one new package. `cargo deny check`: all four parts pass |
| Program size, release | 13,228,032 → 13,562,880 bytes, **+335 kB** |
| Idle | 16 ms of processor time in 60 s for the main process, on sample data. The questions to Windows' list are not part of this measurement |
| `unsafe` | none in our code; forbidden by the workspace |

## 7. Texts

All 27 copied keys equal the mobile catalogue in English and Slovak, with every plural form (compared by script). No reminder key is missing. Slovak plural choice 1, 2–4, others is right, and the number is always the first argument in every plural text. The two new Slovak texts read well.

The language is that of Windows, not the one chosen in Tabula. A student who switches Tabula to Slovak on an English Windows gets English reminders. Noted by the author; fix it when the choice is stored on the Rust side.

## 8. Leftovers on this computer

**I removed nothing:** all that the spike's `clean` and the app's `cancel_all` remove was already gone.

| Looked at | Found for any Tabula identity |
|---|---|
| Waiting and shown toasts, 11 identities | 0 |
| URL schemes, app identities, click handler, start menu, scheduled tasks, start at sign-in | none |
| Windows' notification settings | none. The key of the earlier test identity `….spike.qalink` named in the hand-over is **not there** as seen from my process; such views can differ between packaged and normal programs |
| Windows' own bookkeeping | 9 keys under `PushNotifications\Backup` (`.desktop.test` and eight `.spike.*`), a few app-list entries for `.spike.*`, rows in the notification database. No student data. No clean-up command of ours covers them; I left them |

## 9. Findings

No blocking finding.

| # | Before | Finding | Fix |
|---|---|---|---|
| S1 | the first write command is merged | writes can forget `data_changed()` | section 3 |
| S2 | reminders ship | no "hide titles", no switch for this computer; reminders switch themselves on with imported rules | section 5 |
| S3 | reminders ship | a click, a visible popup, restart and sleep have not been seen by a person | tests W1 to W5 of the spike report |
| S4 | reminders ship | when the limit of 300 cuts the plan, "Open Tabula to keep reminders coming" still waits for day 13, days after the last held reminder | place it on the last fully held day |
| S5 | reminders ship | a toast already shown stays when its item is moved or renamed | also take back shown toasts whose item no longer matches the text |
| S6 | sign-out is built | planning resumes after `cancel_all()` | section 5 |
| S7 | the installer | uninstalling must cancel the toasts and delete both keys; there is no command for it | a switch of the app, as the spike report §5 asks |
| S8 | the next change to SECURITY.md | the link is not listed | add: scheme, who may call it, "opens the window only, its text is ignored", and that the sign-in callback is never accepted through it. Any later reading of the text needs a new review |
| N1 | – | the two remarks in section 1 | |
| N2 | – | after 15 days nothing says what came while Tabula was closed; the spike design had such a list | planned, needs the last-run time |

**The day-13 toast** is an owner choice, as the author says. It contains no student data and respects quiet hours and lessons.

## 10. Not checked

A real click, a popup on screen, the lock screen, restart, sleep, ARM64, an installed app. **The macOS build:** no target is installed here; CI has to show it. The author's by-hand test against real Windows was not repeated; Windows' event log does show its two deliveries, one shown directly and one scheduled.

## 11. Reviewed content

`git hash-object`, paths sorted; `Cargo.lock` and `commands.ts` as they stood. SHA-256 over these lines (`<hash>`, two spaces, `<path>`, LF): `ed1e6bbb7878736e1e214c9479e508d43363b18eb21dcad0cbf2429ed0860551`.

```text
73df1d5fa23b28b041434c83544df07fe5f17c9b  Cargo.lock
fac95f2225cce1bedad16291172d23d2dce6d50e  apps/desktop/src-tauri/Cargo.toml
9bfc6714333ce85f4eaba33f12ce1611d34d3a21  apps/desktop/src-tauri/build.rs
942d55fd2d1c20780728ba1916cc06612466289a  apps/desktop/src-tauri/capabilities/main.json
b9e3afa84be509b9812cd376b62546d16eb1bb80  apps/desktop/src-tauri/permissions/autogenerated/reminder_status.toml
a60021ab1f71e76b5cb74c63486bb0bd92c468f5  apps/desktop/src-tauri/src/commands/mod.rs
6e0d0b72de8de7ff76dfa045342c70ac22cfdba4  apps/desktop/src-tauri/src/commands/tests.rs
9392e3358eff10cf3be425b5ee48e2fc002033a9  apps/desktop/src-tauri/src/lib.rs
a591e4c9500482ebcf063be5040a85eeaf076102  apps/desktop/src-tauri/src/reminders/fake.rs
8a5e3f62a8c48181118219eb5f27f0d3653e4954  apps/desktop/src-tauri/src/reminders/mod.rs
86fe9ec8505b45a8f5b91d0bca62ec0390e16092  apps/desktop/src-tauri/src/reminders/tests.rs
b4ba8afbc4cd79ef622090866ef6bc274ce1c473  apps/desktop/src-tauri/src/reminders/texts.json
b125fbc147d2814098efeb48b6edf5f9849b58a2  apps/desktop/src-tauri/src/reminders/texts.rs
0482076c647d315a356b8b1eb082f2dcf1700a4b  apps/desktop/src-tauri/src/reminders/toasts.rs
4fea7dbe291cb695f55f9686daa57b70091a9a94  apps/desktop/src-tauri/src/state.rs
5927e6b23568d007deeeee81441f22806039424d  apps/desktop/src/lib/bindings/NextReminder.ts
3e4ed751a6d8c11c905844d7d4c86067e52e355b  apps/desktop/src/lib/bindings/ReminderPermission.ts
4651d9d253a5d584799a5d68916a65cea178a65c  apps/desktop/src/lib/bindings/ReminderProblem.ts
83be6c4ea4fd60b38285e504f5a15c1365e39c05  apps/desktop/src/lib/bindings/ReminderStatus.ts
08dbdcabe1a21cfd5de989833f668b2339cb1a2d  apps/desktop/src/lib/commands.ts
```
