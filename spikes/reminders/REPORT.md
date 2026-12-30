# Reminders with the app closed: spike report

2026-12-30, Windows 11 26H2 (build 26300), x64. No Mac and no ARM64 computer was available. Synthetic data only.

Evidence marks: **O** observed on this PC · **D** read today, source in brackets (§9) · **S** read in a search summary only · **A** assumed · **U** unverified, needs a person (§8).

## 1. Answer

| | Recommended | Fallback |
|---|---|---|
| **Windows 11** | **Scheduled toasts held by Windows**, for the running and the closed app alike. They arrive within 0.6 s with no process of ours alive (O), **once the app has shown its first toast** (§3) | The running tray app shows them itself; start at sign-in only if the student switches it on |
| **macOS** | **`UNUserNotificationCenter` with calendar triggers** (D, not tried) | The same tray route; a login item only if the student switches it on |

Three warnings about the Windows result:

- **Microsoft's pages contradict each other.** One says scheduled notifications appear "regardless of whether your app is running" [1]; the reference page for the very call we need says that desktop apps cannot schedule a toast [2], and another limits it to WinRT apps [3]. On this PC it works for an unpackaged desktop program (O). Keep the fallback, and repeat the check on each new Windows version and on ARM64.
- **Windows silently drops scheduled toasts of an app that has never shown one.** Found by the review, reproduced and cured here (§3). Without the cure every new installation would lose its reminders.
- **No popup was seen.** Windows recorded each toast as delivered and kept it in the notification centre. The review read this PC's undocumented quiet state as 2, "alarms only": do not disturb is the **probable cause, not proven**. The first manual test (W1) settles it.

## 2. Routes and situations

| Route | (a) running in the tray | (b) closed by the user | (c) restarted, app not opened | (d) sleep, clock, zone, daylight saving |
|---|---|---|---|---|
| **Windows scheduled toast** | A: the same path, no code of ours takes part | **O: arrives**, after the first shown toast 12 of 12, 0.1–0.5 s after the time; before it, lost | U. D: dropped if the PC was off at the time and stays off for more than 5 minutes [1]. Whether later ones survive the restart is not stated | Zone and daylight saving: Windows holds a fixed instant (O, read back), so our re-planning must move it. Sleep and changed clock: U |
| **Tauri notification plugin** | D: shows at once; schedule and grouping are ignored on desktop [4] | nothing | nothing | nothing |
| **Tray process with its own clock** | O: 1 ms to 2 s late with a look each second | nothing | only with start at sign-in | O with a simulated clock: 1 h forward shows what is less than 5 minutes late and lists the rest as missed; 1 h back repeats nothing. Real sleep: U |
| **Start at sign-in** | as the tray | nothing after Quit | D: starts at sign-in, no promise how soon [5] | as the tray |
| **Windows Task Scheduler** | O: started our closed program 0.7 s after the minute, which showed the toast | O: same | U. D: `StartWhenAvailable` catches up, after a delay of 10 minutes by default [6] | D: can wake the PC, the screen may stay off [7] |
| **macOS calendar trigger** | D: the app must say itself that it wants to be shown while in front [8] | D: the system delivers, the app need not run [8] | U: not stated | U. D: notifications received while asleep can show at wake, if the user set "Lock Screen" [9] |
| **macOS login item** | as the tray | nothing after Quit | D: starts at the next logins, can need the user's approval [10] | as the tray |

**Why not the Task Scheduler:** one more place where student data is stored, one task per reminder or a repeating program start, minute precision, and entries that look like unwanted software. Its one advantage is catching up after the PC was off; our "while Tabula was closed" list covers that.

## 3. How delivery was checked

- The scheduling program had ended; the process list held none of ours. Then Windows' own log `Microsoft-Windows-PushNotification-Platform/Operational` was read: event 2418 names the source "Scheduled", event 3153 says "is delivered to" our ID (O).
- A later process read the notification centre through `ToastNotificationManager.History` and found the same tags (O).
- **Not verified:** popup and sound on the screen, look of the buttons, a real click, the lock screen.

**The first toast (B1 of the review).** "12 of 12" above held only because each identity had shown a toast before. With identities that never had:

| Step | Result (O) |
|---|---|
| Schedule first, nothing shown before | accepted, then gone: not waiting, not in the notification centre. Windows logs event 2417 "failed to be submitted … Element not found". Here once with a shortcut; in the review with shortcut, registry entry and no registration |
| `ToastNotifier.Setting` meanwhile | fails with "Element not found" (`0x80070490`): **the signal** |
| Show one toast without popup and sound | the setting reads "enabled" 3–17 ms later |
| Schedule after that | arrives (3 of 3 new identities: two shortcuts, one registry entry) |
| Toast scheduled **before**, still waiting when the first one is shown | arrives too: the cure also saves what is waiting |

No Microsoft page read mentions this. Whether other Windows builds behave the same is unknown.

**A trap for every later test:** programs started from a *packaged* terminal or editor write their registry entries into a private copy. Ours looked registered to itself, yet Windows did not see them, and the click handler answered "class not registered" (O). Started by the Task Scheduler, outside that container, everything worked (O). The Start-menu folder was not affected (O). Do not judge registration from such a shell.

## 4. Limits

### Windows

| What | Limit | |
|---|---|---|
| Waiting reminders per app | 4096; the next fails with `0x80070718` | O, D [3] |
| Time to add 4096 / remove 4096 | 29–31 s / 8–9 s, so about 7 ms and 2 ms each | O |
| Earliest | the future; one second ago fails with `0x80070057` | O |
| Latest | 1000 years ahead was accepted | O |
| Tag | 63 characters. Our IDs have 20 | O |
| `Id` property | 16 characters: too short for our IDs, use tag and group | D [11] |
| Whole text with markup | 4,900 letters pass, 5,000 fail (`0x803E0115`); 2,600 two-byte letters fail too (`0x8007007A`), so bytes count. Cut titles by bytes and test the finished text | O |
| Visible text | title 2 lines, the rest 4 lines together | D [12] |
| Buttons and menu entries | 5 together | D [12] |
| Stay in the notification centre | 3 days unless set | O (Windows' own table) |
| **Adding the same tag twice** | **makes two reminders.** Windows does not replace | O |
| Removing the app's identity | **does not cancel**: with the shortcut or registry entry deleted, waiting toasts were still delivered | O |
| Elevated (administrator) app | not supported by the newer Windows App SDK interface; ours not tried | D [13] |

### macOS

- **64 waiting requests per app**: S, from an Apple engineer's forum answer (thread 811171; the forum asks for a human check, so it was not opened). Apple's reference does not state it. Which 64 stay is reported both ways. Keep the mobile budget of 60.
- Permission: asked once; later calls show nothing [14] (D). Ask when the first reminder is switched on, as P-118 says.
- Unsigned or ad-hoc signed builds: forum posts say an unsigned or unbundled program is refused, and that ad-hoc builds can be missing from the settings (S). Treat a development build as unable to prove anything until M2 of §8 is done.
- `tauri dev` on macOS shows notifications under Terminal's identity [4] (D), so it is no test either.

### Buttons with the app closed

| | Windows | macOS |
|---|---|---|
| Click opens the item | Windows starts our registered program and passes the text: O for the start and the call, made by a test program in place of a click; the click itself U | D: the system starts the app in the background for an action [8]; U |
| Done, Tomorrow | same path | same |
| In 1 hour | our handler, or Windows' own snooze (D [12], no program needed, U) | our handler |

**Use our handler for "In 1 hour" too.** A reminder snoozed by us stays in our hands (§7.4). Windows' own snooze keeps a copy whose place in the waiting list we did not check: it might come back for a finished task.

## 5. Identity and what M4's installer must provide

| Build | Identity | Result |
|---|---|---|
| No registration at all | an invented AppUserModelID | O: scheduled and delivered to the notification centre, but Windows made no entry for its notification settings. Nothing can answer a click (A). Not usable |
| Registry: `HKCU\Software\Classes\AppUserModelId\<ID>` with name and `CustomActivator` | same | O: delivered; Windows made its settings entry; the handler starts when called |
| Start-menu shortcut with the ID | what Microsoft asks for [15] | O: delivered; settings entry made |
| MSIX | from the package; needs a manifest entry for the click handler [16] | D only. Tauri documents no MSIX output [17]. Not needed |

Windows installer (NSIS), **required**:

1. A Start-menu shortcut that holds the ID `sk.simondev.tabula.desktop`. Tauri's template does this with the bundle identifier (D, development branch [18]; check the pinned version). The installer can also run without shortcuts, so the app must check and then write the registry form itself.
2. The click handler: `HKCU\Software\Classes\CLSID\{own ID}\LocalServer32` → the quoted program path. Tauri's template has none (D [18]). It must be written again when the path changes, and deleted on removal. The simplest is that the app writes it at start and the uninstaller deletes it.
3. **On uninstall, not on update: run the app once with a switch that cancels all waiting toasts and clears the notification centre, before the files go** (`NSIS_HOOK_PREUNINSTALL` [17]). Otherwise task titles keep appearing for up to two weeks after removal (O, §4).
4. Per-user installation (Tauri's default [17]). A per-machine removal can only cancel for the user who runs it (A).

macOS (A until tested): a real app bundle, one bundle identifier for ever, a Developer ID signature, installed in Applications.

Debug builds use an ID of their own (`….dev`) and **do not schedule when `TABULA_FIXTURE` is set**; otherwise test data reaches the student's notification centre.

## 6. Privacy

- Windows keeps shown toasts as **plain text** in the user's own notification database (O: title and tag readable there). Where waiting ones lie was not found. Any program of the same user can read them (A). macOS: U.
- The lock screen: Windows and macOS each have settings per app or for all [9]. Our texts must be safe there: title of the task or exam, subject and count for "Pack bag", never bring-list items, notes or grades.
- Offer "Hide titles in notifications": the text is then "Homework due tomorrow". It must re-schedule everything, because the waiting text is already with the system.
- Sign-out, profile change, restoring a backup, deleting data and uninstalling all cancel waiting toasts and clear shown ones, which SECURITY.md already asks for.
- Notification mirroring to other devices exists on scheduled toasts [19]; leave it off.

## 7. Recommended design for `apps/desktop/src-tauri/src/reminders`

**One route at a time.** The system holds every reminder, also while the app runs. The app never shows a second copy itself; that is what makes doubles impossible.

1. **Plan** with `tabula_core::reminders::plan`: 14 days. Budget 60 on macOS. On Windows 300 is a sound start: 60 are used up in about two school weeks once lesson reminders are on, 4096 is far away, and 300 cost about 2 s once, then only differences. Set alarms off (`can_ring: false`).
2. **Quiet hours and quiet during lessons at schedule time.** The planner has already moved those reminders. At fire time none of our code runs, so nothing can be decided then. The price: a change made on the phone counts here only after the app has run.
3. **Make the app known before scheduling (the B1 rule).** At **every** start, and before each reconcile run, read `ToastNotifier.Setting`:
   - *enabled*: schedule.
   - *a "disabled" value*: say so in the app, offer the system settings, use the fallback.
   - *"Element not found"*: Windows does not know the app. Show one toast, read the setting again for up to 5 s, then reconcile. If it still fails: the fallback, and say so.

   **Which toast:** when the student switches reminders on for the first time, a visible one, "Reminders are on": they have just asked for it, and it shows whether popups work. **In every other case a silent one**, without popup or sound, removed from the notification centre at once, so that nothing appears by surprise.

   **When Windows forgets the app** (reinstallation, reset notification database, new Windows profile, backup restored on another PC; A for each cause) reminders are already on, so the silent toast runs at the next start and everything is scheduled again. Until that start nothing can come. The uninstaller cancels everything (§5), so a new installation starts from an empty list.
4. **Reconcile against the system's own list**, not against a remembered plan. In this order:
   1. read what is waiting; 2. remove what is not wanted or differs in instant or text; 3. **then** read what is shown; 4. add what is missing, except what is due within 30 s and already shown *for that same instant*. If Windows refuses because the time has just passed, show it directly.
   - **Nothing doubled, nothing lost when a toast fires during the run.** Reading the shown ones after the removals closes the window. The instant travels in the launch text, because the tag alone is not enough: an earlier version compared tags only and would have dropped a reminder that comes again at another instant. Tested by rewriting one toast without pause until after its time: 6 of 6 runs showed it exactly once (O).
   - **Three groups, all ours:** `reminders` (the plan), `snooze` (made by "In 1 hour") and `last` (the day-13 toast). A snoozed one stays as long as its task or exam is open ("Pack bag": until that day begins) and is removed when that is done or deleted. The last one belongs to the wanted list, so each run moves it. The spike kept a snooze over two runs (O); tests cover all three. Count both in the budget.
   - `ReminderDiff::from_pending` is not enough: it takes a waiting reminder as unchanged although its title may differ.
   - Measured with 19 reminders: a second run changes nothing; one task taken away and one renamed gave 4 removals and 2 additions; a duplicate disappears; another zone replaces them all and keeps the tags (O). Compare the text as Windows returns it. Never run two at once.

5. **When to run:** at start · 2 s after the last data or settings change · after sync or restore · at `next_replan` · after a button · before quitting · when the zone changes or the wall clock and the steady clock disagree by more than some seconds. The tray's look every 5 s already sees the last two, sleep included. A Windows timer must not be trusted across sleep: relative timers do not count it [20].
6. **After completing or deleting an item** also remove its shown toast from the notification centre.
7. **"While Tabula was closed":** store the last plan and the last time the app ran. At start list the open items whose time lay between. Do not call them "missed": Windows does not tell us whether the student saw a toast.
8. **`shown_early`** needs the reminders already given at the start of a lesson block: take them from the stored plan where the time has passed.
9. **Click handler:** started by Windows with `-Embedding`, before Tauri and before the single-instance plugin. It opens the store, does the action once, reconciles, ends. If the app runs, the running app must register the handler, so that no second process touches the store. Arguments come from outside: accept only known verbs and a valid ID. A custom link such as `tabula://` may *open* an item but must never *change* one, because any website can call it.
10. **`unsafe`, and a smaller first step.** Scheduling, listing, cancelling and the first toast need none with the `windows` crate 0.62 (O: they ran without any COM start of our own). The click handler needs some, well under 100 lines, and macOS does; both belong in a small crate with its own lints, as the root manifest prescribes. **"Click opens the app" can ship first and the buttons later:** a toast can open a link of our own (`activationType="protocol"`, D [12]) through the scheme that sign-in needs anyway, without that crate. A click on it: U, test W1. On Windows the crate then comes with "Done", "Tomorrow" and "In 1 hour"; until then those buttons are not shown.

**What the student experiences while Tabula stays closed.** None of our code runs, so the reminders are those of the last run:

| Change | Until Tabula runs again |
|---|---|
| Task finished on the phone | it still reminds |
| Timetable or quiet hours changed on the phone | reminders follow the old ones; one can come during a lesson |
| **Travel to another time zone** | reminders keep the instant of home. Eight hours further east a 17:00 reminder comes at **01:00, in the middle of the quiet hours** |
| The PC's clock is changed or wrong | reminders are wrong by the same amount (A; test W4) |
| Summer time begins or ends | right: the planner used the clock times of that day |

What the design does about it: the first look of a running app, tray included, sees the new zone or clock and plans everything again, normally within 5 s, so a student who lets Tabula run in the tray is not woken. With Tabula closed **nothing prevents it**; Windows offers no rule that we could leave behind. The quiet-hours setting therefore says: "After travelling, open Tabula once so that reminders and quiet hours follow the new time." Do not disturb of the system is the only protection that works without us.

**The app has not run for a week:** reminders keep arriving for the 14 planned days, with the state of the last run: a task finished on the phone still reminds. Then silence. Proposal for the owner: on day 13 one last toast, "Open Tabula to keep reminders coming": one only, without student data, outside quiet hours and lessons. If the budget dropped reminders, the app says so.

**Fallback** if adding fails, the identity is missing or notifications are off: the ticker of `src/plan.rs` in the tray thread. The app then says "Reminders come only while Tabula is running" and offers start at sign-in.

**Start at sign-in** (from documentation and code only; nothing was registered): Tauri's plugin writes the `Run` registry value on Windows and a launch agent on macOS [21]; `SMAppService` is Apple's current way [10]. Off by default. It costs one app in memory all day: 87 MB idle with its window (measured in M0), hidden not measured. The switch belongs in Tabula; Windows also lists it under Startup apps (A). The Windows uninstaller already removes the value [18].

**Settings the student needs:** reminders on/off · rules per kind · quiet hours · quiet during lessons · hide titles · start with the computer (off) · "Send test" · one status line: "Next reminder: Wed 17:00", or the reason why none can come, with a button to the system's settings. Windows reports the setting through `ToastNotifier.Setting`; "Element not found" is not "denied" but the B1 signal (point 3). The student should also learn that do not disturb hides popups: "Reminders are in the notification centre while do not disturb is on." Whether the "urgent" toast type fits exams was not tried.

**What the app may promise:** "Reminders also come when Tabula is closed. If the computer is off or asleep at that time, they can be missed; you will find them when you open Tabula." Only after W1–W5 have passed.

## 8. Test plan

Automatic: the five tests here move to the module (reconcile twice, snooze and last toast, fired during the run, zone, clock jumps); plus: an unknown app shows the first toast before anything is scheduled, visible only on first switching on; still unknown afterwards means fallback; and title over the byte limit, control characters, unknown verb, "Done" twice, sign-out leaves zero waiting. `cargo test` needs no Windows for them.

### Manual on Windows

**Start from a normal Command Prompt**: press Win+R, type `conhost cmd`, Enter. Not from an editor, and not from Windows Terminal, which is itself a packaged app (§3). `cd` to `spikes\reminders`, run `cargo build`, then `set S=target\debug\reminder-spike.exe`. Output is in `target\debug\spike.log`.

**Check the shell first:** `%S% register lnk link-com`, then `%S% task now see lnk`. The last line of the log must say `class true, link true`. If not, Windows does not see the registration: use another window.

| | Do | Expect |
|---|---|---|
| **W1 is a popup visible?** | Note whether do not disturb is on (Settings → System → Notifications). Switch it **off**. `%S% show lnk w1`, then `%S% add lnk w1b 60 Test` and wait | each time a popup with sound and three buttons. Press Done: the log shows `SERVER started` and `ACTIVATED … done`. Repeat for Tomorrow, the text, and Snooze (again after 1 h; look at `%S% pending lnk` meanwhile). Once more with do not disturb **on**: only in the notification centre. **Then put it back as it was** |
| **W2 fresh app** | A name never used before on this PC, here `w2a`; for a second try `w2b` and so on, because Windows remembers them. Show nothing first. `%S% register w2a link`, `%S% setting w2a`, `%S% add w2a first 30 First`, wait | "Element not found"; the toast never comes. Then `%S% prime w2a`, `%S% add w2a second 30 Second`: no popup from the first command, the second toast comes. If "first" does come, note the Windows build: the fault is gone there |
| W3 restart | `%S% register lnk link-com` again (W2 replaced the shortcut). `%S% add lnk near 600 Near`, `%S% add lnk far 1500 Far`; restart, sign in, open nothing | both arrive. Again with the PC off until 10 min after "near": "far" arrives, "near" does not. Do it three ways: restart, shut down (fast start-up), hibernate |
| W4 clock and zone | **Warning: a wrong clock can break sign-ins, synchronisation, calendars and builds. Save your work and close other programs first. Note the zone and whether "Set time automatically" and "Set time zone automatically" are on.** One toast due in 30 min; set the zone two hours away; put it back. Then a new one, clock 1 h ahead | zone: the instant stays. Clock: note what happens. **Afterwards set the zone back, switch both automatic settings back as noted, press "Sync now", and compare with a phone** |
| W5 sleep | one in 5 min, one in 30 min; sleep now, wake after 7 min; again, wake after 20 min | for each: at wake, late, or never. Once on mains, once on battery |
| W6 lock screen | lock with one due in 1 min | what is shown, with previews on and off |
| W7 off | turn off notifications for the spike in Settings, `%S% setting lnk`; switch them on again | a value other than 0, no toast |
| W8 end | `%S% task now clean`; `%S% pending lnk`. `clean` knows only the names of §9, so also delete for each W2 name the entry `HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\sk.simondev.tabula.desktop.spike.w2a` | 0 waiting; the shortcut is gone |

**W2 matters most for the real app:** install it on a PC or a new Windows account that never had it, switch reminders on, close the app, and see the first reminder arrive. Then uninstall, install again, and repeat.

Repeat W1–W5 on ARM64 (the code passes `cargo check` for `aarch64-pc-windows-msvc`; it never ran there) and with the installed app, after an update and after an uninstall.

**macOS** (`macos/`, never compiled). In Terminal, in that folder: `sh build.sh`, then `P=ReminderProbe.app/Contents/MacOS/probe`. The log is `reminder-probe.log` in `$TMPDIR`.

| | Do | Expect |
|---|---|---|
| M1 permission | `$P ask`; if refused without a question, `open ReminderProbe.app --args ask` | one question; `granted true`; the app is listed in System Settings → Notifications |
| M2 signature | the same with `sh build.sh none`, `sh build.sh -` and a Developer ID; rebuild and look whether the permission stays | which builds may notify |
| M3 closed | `$P add a 60 Test`; no process left | it appears after 60 s. Press Done: the log shows `pressed done` |
| M4 limit | `$P fill 100`, `$P pending` | the number, and whether the first or last ones stayed. `$P clear` |
| M5 restart, sleep | as W2 and W3 | note each |
| M6 zone | `add` in 30 min, change the zone, `pending` | follows the wall clock or the instant |
| M7 | `$P clear`, delete the app | 0 waiting |

## 9. What the spike did to this PC

**Created:** identities `sk.simondev.tabula.desktop.spike.{none,reg,lnk}`, and for the second round `….spike.{new1,new2,new3}`; a Start-menu shortcut; registry keys for the identity and the click handler (inside and outside the container of §3); Windows' own notification-settings keys for them; one task in the Task Scheduler, replaced several times (in both rounds); toasts, at most 4096 waiting.

**Removed and checked, inside and outside the container:** 0 waiting, 0 in the notification centre, no shortcut, no registry key, no task, no process.

**Left:** six rows (the review left two more, `qalink` and `qareg`) with these identities in Windows' internal notification database, without content, and lines in Windows' event log. There is no supported way to remove them. Nothing was registered to start at sign-in, no system setting was changed, the PC was not restarted, put to sleep or its clock changed.

Commands: `cargo test`; `reminder-spike sync lnk base <ms since 1970>` puts the plan of the `secondary` fixture (scripted instant 2026-10-13 10:20) at that time, `edited` and `zone` are the variants; `prime`, `race`, `limits`, `running <name> <jump s>`, `task <HH:MM|now> <command…>`, `clean` (once directly and once through `task now clean`).

## Sources (all read 2026-12-30)

1. <https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-scheduled>
2. <https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotificationmanager.createtoastnotifier>
3. <https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotifier.addtoschedule>
4. <https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/notification/src/desktop.rs>
5. <https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys>
6. <https://learn.microsoft.com/en-us/windows/win32/taskschd/tasksettings-startwhenavailable>
7. <https://learn.microsoft.com/en-us/windows/win32/taskschd/tasksettings-waketorun>
8. <https://developer.apple.com/documentation/usernotifications/scheduling-a-notification-locally-from-your-app> and the archived guide <https://developer.apple.com/library/archive/documentation/NetworkingInternet/Conceptual/RemoteNotificationsPG/SchedulingandHandlingLocalNotifications.html>
9. <https://support.apple.com/guide/mac-help/change-notifications-settings-mh40583/mac> (macOS only; the Windows part of §6 is A)
10. <https://developer.apple.com/documentation/servicemanagement/smappservice/register()>
11. <https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.scheduledtoastnotification.id>
12. <https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-content>
13. <https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/>
14. <https://developer.apple.com/documentation/usernotifications/asking-permission-to-use-notifications>
15. <https://learn.microsoft.com/en-us/windows/win32/shell/enable-desktop-toast-with-appusermodelid>
16. <https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-dotnet>
17. <https://v2.tauri.app/distribute/windows-installer/>
18. <https://github.com/tauri-apps/tauri/tree/dev/crates/tauri-bundler/src/bundle/windows/nsis>
19. <https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.scheduledtoastnotification>
20. <https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-setwaitabletimer>
21. <https://github.com/tauri-apps/plugins-workspace/tree/v2/plugins/autostart>
