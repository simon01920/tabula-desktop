# QA review: W9 performance harness, development switches, watchdog

Date: 2026-12-30. Reviewer: independent Opus QA (wrote none of the reviewed content).

**VERDICT: PASS for M0, with a gate:** S1 and S2 must be fixed before any screen holds text that is not saved yet, that is, before the first M1 editor work is merged. The other should-fix items belong in this change or the next one.

## 1. Reviewed content

Working tree, delta against `66e02d5`: `apps/desktop/src-tauri/**`, `scripts/perf.mjs`, `docs/PERFORMANCE.md`, 30 files. SHA-256 over `<blob>  <path>` (LF, sorted by path): `19e9c57b0899768f01c8437dec2c1975830e82e010f6f9da5e7d3cea23049e71`. Changed files:

```
3c8d85fdcdaa836f8028ee5159e0c1dd27c12703  apps/desktop/src-tauri/Cargo.toml
93c781dc58f744adbd4998c3e84e997f35e0f928  apps/desktop/src-tauri/src/commands/mod.rs
eec48f682d274747b5c0c77f0399997249696aa4  apps/desktop/src-tauri/src/commands/tests.rs
91bbf578c7670b53fef3ef499fdcacf7770f1883  apps/desktop/src-tauri/src/lib.rs
2fab2e4fa37a285e11311ea0c57d6a48e57e1aab  apps/desktop/src-tauri/src/state.rs
3852faa5f7d13feb97026292560316bdf07dd349  apps/desktop/src-tauri/src/watch.rs
255323a774e5f2281d1ce489eaaf50b11df45880  docs/PERFORMANCE.md
bbac955936c5345f05eb7ff173d9bce7bd51b1c8  scripts/perf.mjs
```

Tests ran on a snapshot with its own app identifier: one release build with default features, one with `dev-switches`. Scoped gates in the working tree pass, 16 tests.

## 2. Measurements repeated on the final code

`scripts/perf.mjs`, five runs each (three for the empty page), same PC. It was in use: about 40 % processor load when the run began.

| Measure | Document | QA median (range) |
|---|---|---|
| Start, new web view data | 1.59 s | **1.31 s** (1.22–1.63) |
| Start, existing web view data | 1.58 s | **1.60 s** (1.28–1.77) |
| Idle private working set | 86 MB | **87 MB** (85–88) |
| of which the app process | 5.5 MB | 5.4 MB |
| Idle private bytes / working set | 185 / 372 MB | 184 / 369 MB |
| Idle CPU, one core | 0.76 % | **0.79 %** (0.61–1.15) |
| Empty page: memory, CPU | 85 MB, 0.51 % (old watchdog interval) | 85 MB, 0.53 % (0.46–1.14) |
| After all four views | 102 MB | **102 MB** (101–102) |
| After 200 switches | 147 MB (145–149) | **149 MB** (146–**190**) |
| `today` p95 | 2.8 ms | **3.3 ms** (3.0–3.5) |
| `timetable_week` p95 | 4.0 ms | **4.2 ms** (3.6–16.4) |
| `search` p95; worst call | 2.6 ms; 5.3 ms | **3.1 ms** (3.0–5.9); 55.6 ms |
| Default executable | 13,165,568 bytes | 13,212,160 (built with cargo directly) |

The document is confirmed within the spread. All figures stay far below 250 MB.

**2,000 view switches, one run.** Private working set after each 200: 194, 193, 191, 192, 192, 192, 193, 195, 194, 193 MB. After a forced collection 144 MB, a minute later 142 MB. The script heap stays at 4–11 MB and the page at 117 elements at every sample. **Bounded: a plateau, not a leak.** Memory the browser engine keeps for reuse explains it.

**Method**

| Question | Judgement |
|---|---|
| Which processes count | Right: the app and all descendants by parent ID, filtered by name; 7 in every sample. An unrelated WebView2 app is not counted |
| Private working set | Right: it is the figure the release matrix names for Windows |
| "Start" | Ends when Rust has the first `today` answer. The target means real data **drawn** and input accepted, first launch after a reboot. The document says so. The true value is higher by the drawing time (S5) |
| Statistic | The matrix decides by the worst run, the table leads with the median. It shows the range, and nothing would change |
| Data | the `secondary` sample, not the "typical set" of the matrix; stated in the document |

## 3. Watchdog

**What "replace" does.** It ends only its own process. The second start hands over and exits; the first instance then shuts down in the normal way and starts its own executable again. It never looks up or terminates another process. The lock is a named object of the Windows session and the app identifier, so another user's session or an unrelated program is not touched.

| Situation | Result |
|---|---|
| Minimised 110 s; hidden 110 s | stays |
| All processes suspended 100 s, then resumed (simulated sleep) | stays |
| Tray menu held open 110 s | stays |
| Script stopped in the debugger, 130 s | stays |
| Second start, idle app | stays, comes to the front |
| Browser process killed | exits after 35.5 s and 36.3 s, code 1; WAL gone, folders removed |
| Page process killed | exits after 67.9 s |
| Browser process killed, then a second start | replaced after 0.2 s; the new instance opens the store and search is complete |
| Browser process frozen while the window is being made | exits after 70 s, **without any message** |
| **Healthy app with an open `alert` box** | **exits after 68.9 s** (S1) |
| **Healthy app, page busy for 9 s, second start** | **restarted after 7.3 s** (S2) |

**Store.** The exit path closes the store first; the WAL file is gone after every watchdog exit and the next start reports nothing. I could not hit the moment of a search catch-up: with 9,000 long tasks it was already finished about 1.4 s after the start. By reading: closing waits for the one short transaction under way, the indexing thread then finds no store and ends, and the store continues where it stopped.

**Tray.** On a replacement the icon goes away in the normal shutdown. On the 35–70 s exit the process leaves directly, without the tray clean-up, so Windows may show a dead icon until the pointer passes over it (by reading, not seen).

### What must be true before M1 (an editor with unsaved text)

1. A missing answer alone never ends or restarts the app. "Dead" means a reported failure of the browser or page process, not silence.
2. A page process that dies is reloaded in the same window from the store; the app stays.
3. Message boxes, the print dialog, file dialogs and "leave page?" questions pause the watchdog.
4. A second start on an app that does not answer brings it to the front and **asks** "wait or restart".
5. Typed text reaches Rust and the disk continuously, so that a kill at any moment loses at most the stated save interval. A test kills the page while typing.
6. Before leaving, pending note operations are written; waiting for the store has a time limit.
7. The user is told why the app closed.
8. From M2: a window closed to the tray or destroyed to save memory is not a dead app. Today a missing window counts as a failed look.

## 4. Development switches

- Default release build: none of `TABULA_FIXTURE`, `TABULA_NOW`, `TABULA_TZ`, `TABULA_WEBVIEW_DIR`, `TABULA_PERF`, the fixture path, the folder prefixes or the title mark is in the binary. All are in the feature build. Only the harmless text "perf: first-today" remains; nothing can trigger it.
- The title reads "Tabula Desktop [DEV SWITCHES]" when the feature is on.
- The guard test covers default features, Tauri configuration files, workflows and the app's `package.json`.

## 5. Findings

### BLOCKING

None for M0: no screen holds unsaved data, and the M0 interface opens no message box.

### SHOULD FIX

| # | File | Problem | Fix |
|---|---|---|---|
| S1 (before M1) | `watch.rs`, `start` | Any page-modal box stops scripts from answering, so a healthy app is ended while the user reads a question. | Points 1 to 3 above. The WebView2 event for failed processes, and its macOS counterpart, would replace the polling and its CPU cost; try it in a small spike. |
| S2 (now, cheap) | `watch.rs`, `check_after_second_start` | One missed answer within 5 s restarts the app at once, although the file promises that a busy computer is not taken for a dead app. After waking a slow PC, an impatient double click is enough. | Use the same three strikes here. Before M1: ask the user. |
| S3 (now) | `state.rs`, `remove_stale` | The clean-up looks for `tabula.lock` inside each folder. `tabula-webview-<pid>` has none, so the web data of a fixture run that has been open for more than a day is **deleted while in use** (tested; its store folder was kept). Development builds only. | For a web folder, check the lock of `tabula-fixture-<same pid>`. |
| S4 (now) | `docs/PERFORMANCE.md` | Start, view and command figures are from before the last changes. The text also puts the rise from 72 to 85 MB down to the interface, but an empty page measures the same 85 MB; only part of the CPU use (0.79 against 0.53 %) is explained that way. | Put in the figures above or a new run of the script, including the wider range after 200 switches and the 2,000-switch run. Say that the cause of the memory difference is unknown. |
| S5 (before M1 ends) | `perf.mjs`, `mark_first_answer` | The start ends before anything is drawn. | Let the page report after its second animation frame with data, and measure up to that. |
| S6 | `watch.rs`, exit | The app vanishes without a word, also when the first web view start is only very slow. | Show the existing start-up dialog, at least when the window was never finished. |

### NOTES

- N1. The guard test does not read the root `package.json` or `scripts/`. Nobody is stopped from building a bundle with the feature by hand; the title mark is then the only sign.
- N2. Web data folders of fixture runs are removed on a normal close and by the clean-up; similar names such as `tabula-webview-notes` are kept. The real profile's folder is never used for a fixture.
- N3. Closing a fixture run can wait up to 2 s per folder on the main thread. Development only.
- N4. If a thread kept the store locked for good, the watchdog would wait forever in `close()`. No such case is known.

## 6. Not checked

- macOS, Windows ARM64, a cold start after a reboot, an installer, a large real database, a hung main loop.
- Real sleep and wake; only suspending the processes.
- A kill exactly during the search catch-up, and the tray icon after a watchdog exit (both by reading).
- Heavy load over a long time as a cause of three missed looks.

## 7. Follow-up check (2026-12-30)

**VERDICT: PASS.** Same file set as section 1, SHA-256 `cf04c4a865a7ab2560eabbd334629b58e69ede85548d845e7c673894d0c899fd`. Scoped gates pass, 17 tests. Checked by hand on a debug build with its own identifier.

| Item | State | Evidence |
|---|---|---|
| S1 | **RESOLVED** | An open `alert` box for 110 s: the app keeps running. The rule now ends a running app only on a reported failure; silence counts only while the first window is being made |
| S2 | **RESOLVED** | Page busy for 20 s, window minimised, second start: it exits 0, the first instance stays, **its window is restored and in the foreground**, and later closes normally |
| S3 | **RESOLVED** by reading | the web folder is now judged by the lock of the store folder with the same number; not tested again |
| S4 | **RESOLVED** | The figures equal section 2; the cause of the memory difference is given as unknown. Two left-overs: "drawing time" is still listed as not measured, and the last line mentions the old 1,000-switch run |
| S5 | **RESOLVED** as a method; the 1.20 s was not measured again | the "drawn" row ends two animation frames after the Today card appears |
| S6 | **RESOLVED** | Killed browser process: exit after 34.6 s; the next start says "Tabula Desktop was restarted after its window stopped responding."; the start after that says nothing |

**The trade-off is right.** With a killed page process the app ran on for 100 s and through a second start, and closed normally in 0.6 s. For M0 that is acceptable: nothing is unsaved, and closing and starting again repairs it. Ending healthy apps would be worse. For an editor a blank window is not acceptable, so reloading the page is rightly an M1 condition; it is listed in `watch.rs` with the others.
