# QA review: P4 reminder delivery spike

Date: 2026-12-30. Reviewer: independent Opus QA (wrote none of the reviewed content). Subject: the conclusion in `spikes/reminders/REPORT.md`; the code is disposable.

## Verdict: REJECT as written (first round); PASS after the changes, see section 8

**The direction is right:** let the system hold the reminders, reconcile against its list, keep the tray as a fallback. **But the design as described would lose every reminder on a fresh installation (B1).** The spike could not see this, because every one of its test identities had shown a toast before its first scheduled one. The cure is small and tested below. B1 and S1 to S4 are changes to the report, not new research.

Reviewed: 9 files, uncommitted. SHA-256 over `<blob>  <path>` (LF, sorted by path): `fdf1b3add5a54e2f3bb6a1643e8de4d6e53b09fe272f17db05d341a59daa4d65`

```
bb33919afe561f417877fa7f2fc8ef8b34fc43c9  spikes/reminders/.gitignore
07bb79fa7cb0542f6f8b7976f1a77f10c734a9d9  spikes/reminders/Cargo.lock
884eaecf486bc20f0e2c0f463b606a69ebd88283  spikes/reminders/Cargo.toml
8bf40c381b9f3ee889107a9d4fed2384d74f4ce1  spikes/reminders/REPORT.md
2a8cf982ddfa0310b68143b72964db151f4134d6  spikes/reminders/macos/build.sh
ed98eee9c9b81dc91d20cf4a174cc54350c069a4  spikes/reminders/macos/probe.swift
a7d7596138fd30513e70425cddcaa7122c79d417  spikes/reminders/src/main.rs
6e3e3e6904e798db7a401304ab07c07e8d5924e3  spikes/reminders/src/plan.rs
6e511b3f276f88b7b0dcf09b108c6b97dd62e902  spikes/reminders/src/win.rs
```

## 1. My own test

Windows 11 build 26300, x64, started from a process without package identity. Three **new** app identities; the spike's own program did the scheduling. No system setting was changed.

| Identity | First scheduled toast | What Windows logged |
|---|---|---|
| Start-menu shortcut | accepted, listed as pending, then **gone: not delivered, not pending** | event 2417 "failed to be submitted … Element not found" |
| Registry entry | the same | the same |
| none | the same, and a second one too | the same, twice |

| Then | Result |
|---|---|
| Shortcut identity: one toast shown directly, then one scheduled | arrives |
| Registry identity: one **silent** toast (popup suppressed, no sound, removed after 2 s), then one scheduled | arrives |
| `ToastNotifier.Setting` | "Element not found" for identities that never showed a toast, "enabled" for the others: **a usable signal** |

A [public bug report](https://github.com/nsgo-dev/nsgo/issues/4380) of another project describes the same fault and the same cure. I found no Microsoft page that mentions it.

**Why no popup appeared.** The shell's quiet state on this PC reads 2, which means "alarms only". It is an undocumented value, read without changing it, a few minutes after the author's last tests. In that state Windows puts toasts into the notification centre without a popup, which is what the author saw. My delivered toasts also reached the centre, and no new shell window appeared; my window watcher was never proven on a visible popup, so this is supporting evidence only. **Probable cause: do not disturb. Not proven** until a person looks with it switched off.

## 2. Evidence levels

| Claim | Check | Judgement |
|---|---|---|
| 12 of 12 delivered 0.1–0.5 s late, no process of ours | the spike's log and Windows' log show 12 events with source "Scheduled", each followed by "is delivered to" | true, **but only for identities already in use** (B1) |
| Contradiction in Microsoft's pages | all three pages opened | real. See below |
| 4,096 limit, tag 63, about 5 KB, same tag twice gives two, one second in the past fails | log | right. The two-byte case fails with another code (`0x8007007A`) than the one printed beside it |
| Removing the identity does not cancel | log: both "orphan" toasts arrived | right |
| Dropped after 5 minutes off | current page | documented, correctly marked |
| Zone replaces all 19 and keeps the tags; second run changes nothing; rename and removal give 4 and 2 | log and 3 tests, which pass | right |
| Click handler starts and is called | log | right, and correctly marked as not a real click |
| macOS: the system delivers while the app is not running | Apple's page: "If the delivery of the notification occurs when your app isn't running or in the background, the system interacts with the user for you" | documented; the level is right |
| macOS: 64 pending | search summaries only, the forum refused the page to me as well. They disagree on which 64 stay | level S is right |
| `unsafe` not needed for scheduling | true for the scheduling calls, but the spike always runs an `unsafe` COM start first | mark it assumed until tried without |

**Which Microsoft page applies?** None promises this to an unpackaged desktop app with its own app ID.

- "[Desktop apps cannot schedule a toast](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotificationmanager.createtoastnotifier)" stands in a section that also speaks of the Start *screen* and links to Windows 8 material. It is contradicted by what happens on Windows 11.
- "[Only supported in applications which use WinRT as their default application framework](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotifier.addtoschedule)" is a support statement. By its wording our app is outside.
- The [scheduling guide](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-scheduled) (updated July 2026) is written for the Windows App SDK, uses the same call and does not exclude unpackaged apps. It uses the overload without an app ID, which is not our case.

So: **it works in practice, without a guarantee.** Keeping the fallback and repeating the check on each new Windows version is the right answer.

## 3. The design

**Reconciling (point 3 of the report)**

| Case | Judgement |
|---|---|
| Stale reminder after a change, duplicates, renamed item | sound: the system's list is the truth, and time and text are compared |
| Clock set back or forward | a pending toast keeps its instant, the next run corrects it; the running app sees the jump. Real behaviour of Windows untested, and marked so |
| 14 days, more than the budget | the planner keeps the nearest ones and says that some were dropped. Show that to the student |
| "In 1 hour" and the day-13 toast | **gap, S2** |
| A toast that fires during the run | **gap, S3** |

**Quiet hours at schedule time: defensible, and the only choice**, because none of our code runs at the time of delivery. Summer time is right, since the planner works with wall-clock times. What the student experiences while Tabula stays closed:

| Change | Effect until Tabula runs again |
|---|---|
| Task finished on the phone | still reminds |
| Timetable or quiet hours changed on the phone | reminders follow the old ones; one can come during a lesson |
| Travel to another time zone | reminders keep the home instant. Eight hours further east, a 17:00 reminder comes at 01:00, **inside quiet hours** |
| PC clock wrong | reminders are wrong by the same amount |

The report names the first case only. The others belong in it and, in one sentence, in the app (S4).

**Privacy.** Shown toasts lie as plain text in the user's own notification database; confirmed as plausible, with no content of ours left there. I looked for a *waiting* toast in that database: neither its title nor a row is there, so its place stays unknown, as the report says. The rule "title, subject, count; never notes, grades or bring lists" is right, and so is "hide titles". Decide also whether the lock screen shows titles by default.

**The crate with `unsafe`.** Needed only for buttons that work while the app is closed, and for macOS. In the spike the Windows part is the handler object, its class factory and its registration, well under 100 lines; the shortcut code belongs to the installer. A separate crate with its own lint, no other task, and a review of every `unsafe` block is right. A smaller first step exists: ship M2 with "click opens the item" and add "Done", "Tomorrow" and "In 1 hour" with the crate.

**The day-13 toast** is a fair owner question. If accepted: no student data in it, inside quiet-hour rules, one only.

## 4. Is the PC clean?

Looked at, before my own test: Start menu and desktop, app identities, notification settings, click handlers, start-at-sign-in entries, scheduled tasks, processes. **Nothing of the spike was left.** Pending and shown: 0 for its three identities. Its three rows in the notification database exist, without content, as stated.

My test added two rows of the same kind (`….spike.qalink`, `….spike.qareg`) and event-log lines. Its shortcut, registry entries and toasts are removed and checked.

## 5. Findings

### BLOCKING

| # | Where | Problem | Fix |
|---|---|---|---|
| B1 | §1, §3, §4, §7 (settings) | The first scheduled toasts of an identity that never showed one are lost without an error. §7 even has the sign of it, but says to treat "Element not found" as "unknown". | State the condition beside "12 of 12". In the design: before scheduling, read `Setting`; on "Element not found" show one toast, best the visible "Reminders are on" when the student switches them on, otherwise a silent one; read `Setting` again and use the fallback if it still fails. Do this at **every** start, because a reset notification database brings the state back. |

### SHOULD FIX

| # | Where | Problem | Fix |
|---|---|---|---|
| S1 | §1, §8 | "Why is unknown". | Name do not disturb as the probable cause. Say in the app that it hides popups; look at whether an allowed priority app or the "urgent" toast type fits. |
| S2 | §7.3, §4 | Reconciling removes everything that is not in the plan. Toasts made by our "In 1 hour" button and the day-13 toast are not in the plan, so the next run would delete them. | Store snoozes and add them, and the last toast, to the wanted list. Count them in the budget. |
| S3 | §7.3 | A toast that fires between reading the list and adding is missing from the list and still wanted: it is added again, and shown twice or refused. | Leave alone what is due within the next half minute; treat a refusal for a past time as normal. Add a test. |
| S4 | §2, §7 | The effects of zone, clock and timetable changes with the app closed are not told. | Add the table of section 3. |
| S5 | §8 | See section 6. | |

## 6. The manual tests

Safe for the owner in general: they create only what `clean` removes. Changes needed before they are run:

1. **Add the most important test: a new identity, first toast scheduled, nothing shown before.** `lnk` cannot serve on this PC, because it is already known to Windows. Then the same with the priming step, and after a real installation.
2. W1 with do not disturb **off**, once more with it **on**; note the former state and restore it.
3. W2: separate restart, shutdown with fast start-up, and hibernation.
4. W4 changes the PC's clock and zone. Warn that sign-ins, calendars and synchronisation can misbehave meanwhile; close other programs, and switch "set time automatically" back on at the end.
5. "From a normal Command Prompt": on Windows 11 this usually opens inside the packaged Terminal, the trap of §3. Let the tester confirm with `S task now see lnk` that Windows sees the registration.
6. W7 and W8 are missing from the numbering. Say so, or renumber.

The macOS tests are complete for a first look; they need a person with a Mac and, for the signature test, a developer certificate.

## 7. Not checked

Popup and sound as a person sees them, real clicks, lock screen, restart, sleep, clock and zone change, an installed app, ARM64, everything on macOS. Whether the first-toast fault also exists on other Windows builds.

## 8. Re-review (2026-12-30)

**VERDICT on the conclusion: PASS.** The design may be built. The promise to the student still waits for the manual tests W1 to W5, as the report says.

Content: the same 9 files, SHA-256 over `<blob>  <path>`: `4d3cc6f5c946badf3d6b8e80601f1b1db4c5c451102237e2a6201dd5aaf7e3fc`. 5 tests pass.

| Finding | State | Evidence |
|---|---|---|
| B1 first toast lost | **RESOLVED** | The condition stands beside "12 of 12"; §7.3 reads `Setting` at every start and before each run, shows one toast on "Element not found", reads again, else uses the fallback |
| S1 do not disturb | **RESOLVED** | named as probable cause, not proven; the student is told |
| S2 snoozes and last toast | **RESOLVED** | own groups, tested |
| S3 toast firing during a run | **RESOLVED** | Windows' log shows exactly one delivery in each of the 6 last runs. All 6 were shown directly by the program after Windows' time had passed. The other order, Windows delivering between the reading and the adding, is covered by a unit test only |
| S4 zone, clock, timetable | **RESOLVED** | table and the sentence for the student |
| S5 manual tests | **RESOLVED** | below |

**Is §7.3 enough?** The rule is not "once when switched on" but at every start, and that is what makes it sufficient.

| Case | Judgement |
|---|---|
| Reinstalled, Windows still knows the app | tested with an identity whose registration and settings entry were deleted: `Setting` reads "enabled" and the next scheduled toast arrives. No first toast needed |
| Windows has forgotten the app | "Element not found" at the next start, silent toast, everything scheduled again. Until that start nothing comes; the report says so |
| Notifications switched off in Windows | the app says so, offers the system settings and does not promise reminders. Correct. Build note: the fallback through the tray cannot show a toast either, so the text must not say "only while Tabula is running" in this case, but "switched off in Windows". Check again when the window gets the focus, so that switching them on is noticed at once |

**Manual tests:** complete, the visible popup comes first, the fresh identity second. Safe: do not disturb, clock and zone are noted and put back, with a warning; the shell is checked beforehand. One slip: M5 says "as W2 and W3" and should say "as W3 and W5".

**PC:** no shortcut, registry entry, task, start entry or process left; 0 toasts. In the notification database are 8 empty rows, 6 of the spike and 2 of mine.

**Still unverified:** visible popup, real clicks, restart, sleep, clock change, ARM64, everything on macOS.
