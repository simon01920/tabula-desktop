# QA review: `TABULA_WINDOW_AT`, test windows on the second screen

Date: 2026-12-30. Reviewer: independent Opus QA (wrote none of the reviewed content).

**VERDICT: PASS WITH CONDITIONS.** The switch is absent from production builds and the normal path is unchanged. Before the next automated run: fix S1 and S2. During that run: check section 4.

## 1. Reviewed content

Uncommitted delta against `1064fcb`: `apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src-tauri/src/state.rs`, `scripts/perf.mjs`, the switch table in `docs/DEVELOPMENT.md`, and only the `spawn` call in `apps/desktop/tests/render-check.mjs`. The rest of that file was not reviewed. `git diff` of the first four, piped to `git hash-object --stdin`: `7a93a01d92963dc1cee8f1b30f1103635e16161f`.

The app was **not started** (by instruction). Everything about behaviour at run time comes from reading this code and the locked sources of tao 0.38.0, wry 0.58.2, tauri 2.13.1 and tauri-runtime-wry 2.14.0, not from observation. The author's one measured launch was not repeated.

| Check | Result |
|---|---|
| `cargo fmt --check` | clean |
| `cargo clippy -p tabula-desktop --all-targets -- -D warnings` | clean |
| the same for `--release --no-default-features` | clean |
| `cargo test -p tabula-desktop` | 71 passed, 1 ignored |
| `cargo build -p tabula-desktop --release --no-default-features` in a separate target folder, then a search of the program for `TABULA_WINDOW_AT` and `no second monitor` | 0 hits; the debug program has both |

## 2. Findings

### Should fix before the next automated run

**S1. A test window can still open on the primary screen** (`lib.rs:45-51`, `lib.rs:110-135`; `state.rs`, `WindowAt::parse`). This breaks the rule the change itself adds to `docs/DEVELOPMENT.md:61`. Three ways:

- No second monitor, or a value that does not parse: a message on stderr, then the default position. `render-check.mjs` starts the app with `stdio: "ignore"`, so nobody sees the message.
- `x,y` outside every monitor, such as `100,-1100` with no monitor above: it parses, tao finds no monitor for it and uses the primary one. There is **no message at all**, and the document does not mention it.
- `second` with a space around it is refused, although `x,y` is trimmed. In `cmd`, `set TABULA_WINDOW_AT=second && ...` puts exactly such a space into the value.

*Recommendation: refuse to start.* The switch is only set by someone who wants the window off the main screen, so a wrong place is worse than no run. Trim the whole value first. If there is no usable position, or no monitor contains `x,y`, print the reason and exit with 1, before the store is opened. A PC with one screen can still opt in with explicit coordinates such as `60,60`. Let `render-check.mjs` pass on stderr; otherwise a refusal shows up only as "no debug target: is another instance running?" after 15 s.

**S2. `perf.mjs` can flash console windows** (`scripts/perf.mjs:21`, `:26`, `:94`). PowerShell and the build are started without `windowsHide: true`. If Node itself has no console, as under an agent or a background task, each call may open a console window at the system's default place, and there are several calls per app start. Add `windowsHide: true` to these three calls.

Do **not** add it to the app's own `spawn` (`:120`): the release program has no console, and Node passes the option on as "start hidden" (confirmed here: the child's startup information has `wShowWindow = 0`). A hidden window would falsify the drawing times, and `CloseMainWindow` (`:136`) needs a visible one.

### Minor

- **M1. `render-check.mjs` starts the app with `windowsHide: true`.** This is right for the console of the debug program, but the same "start hidden" request reaches the app's window. Whether Windows applies it depends on which `ShowWindow` call comes first, so the window may be invisible. That would suit the owner, but must be known: see section 4.
- **M2. Second starts** (`lib.rs:137-147`). While a test app runs, a user who starts Tabula gets nothing, without a word: the start is handed to the test app, which now stays back. The other way round, a test start while the user's own app is open brings that app to the front, because the switch is not set in *that* process. The scripts guard against this, but `perf.mjs:38` only once, at its beginning; move the check into `withApp`. A manual start has no guard.
- **M3. Unknown primary monitor** (`lib.rs:114-119`). If `primary_monitor()` gives nothing, the first monitor counts as "second", and that may be the primary one. Treat it as "no second monitor".
- **M4. Taskbar and tray.** The window keeps its taskbar button (`WS_EX_APPWINDOW` is set together with `WS_EX_NOACTIVATE`), and the tray icon is created. Both come and go with each run, on the primary taskbar too. Neither takes the focus. `skip_taskbar(true)` in the test branch would remove the button.
- **M5. Performance figures.** `perf.mjs` now always measures an unfocused window, by default on another screen, which may have another refresh rate and scale. `docs/PERFORMANCE.md` does not say so; its earlier figures come from a focused window on the default screen. Add a line at the next measurement.
- **M6. Documentation.** "Never takes the focus" is only supported for Windows; macOS was not tried. Add the off-screen case (or the refusal of S1) and M2.

## 3. The seven questions

1. **Absent from release builds: yes.** `state::DEV` is `cfg!(any(debug_assertions, feature = "dev-switches"))`; without it `Dev::from_env` returns the defaults before it reads anything. The feature is not in `default`, and only `perf.mjs` turns it on, in its own target folder; such a build has `[DEV SWITCHES]` in its title. The gate is a constant, not `#[cfg]`: the code is compiled everywhere and removed by the optimiser, which the search above confirms. Correction to the description: **debug builds** have the switch too, not only the feature.
2. **Parsing: sound except for the space in S1.** Negative numbers, inner spaces, garbage, fractions, a third number and overflow are tested, and the tests would catch a real mistake. Missing: `" second "`. An empty variable counts as unset.
3. **Keyboard assertions should keep working.** The check sends keys with `Input.dispatchKeyEvent` straight to the page, not through the Windows input queue, and turns on `Emulation.setFocusEmulationEnabled`, so `document.activeElement`, focus rings and key handlers do not depend on the active window. Clicks are script calls. Nothing in the check uses the clipboard, native mouse input or the window buttons. To be confirmed by a real run.
4. **Fallback: refuse to start.** See S1.
5. **What still steals focus or flashes.** Closed by this change: first show (`SW_SHOWNOACTIVATE`), the web view's own focus call (`focused(false)` reaches wry as well), clicks on the window, "Open Tabula" in the tray, the second start, both dialogs. The position is set before creation, so the window does not jump, and a blank first paint stays on the second screen. Reminders are simulated in runs with a fixture, a clock or a zone, so no system notification appears; **with `TABULA_WINDOW_AT` alone the real profile and real notifications are used**. Open: S1, S2, M2, M4.
6. **No change when the switch is unset: confirmed by reading.** The builder calls are inside `if let Some`, both dialogs and `focus_main` keep their code and order, and `take_notice` is still called. With the switch set, the notice is not consumed, so the user still gets it later.
7. **Documentation: accurate** apart from S1 and M6.

## 4. To verify in the next real run

1. Note the foreground window every 100 ms through a **complete** render check, not only the launch: it must never belong to the app or its web view processes. Key events make the page ask for the focus, which one launch does not exercise.
2. All keyboard assertions pass: Tab order and rings, F6, menus, Escape, focus returning, Tab staying in dialogs.
3. Is the app's window visible (`IsWindowVisible`) when started with `windowsHide: true` (M1)?
4. Cover the test window completely with another window on the second screen. Chromium may stop drawing covered windows; `perf.mjs` waits for `requestAnimationFrame` without a time limit and has no focus emulation, so it could hang. The render check's screenshots should be tried the same way.
5. After S1: one run each with a wrong value and with coordinates off every screen; both must end with a message and without a window.

## 5. Re-review, 2026-12-30

**FINAL VERDICT: PASS.** S1 and S2 are fixed. Section 4 stays open for the next real run, apart from what the author has measured since.

Same base and files, plus `docs/PERFORMANCE.md`; the same diff as in section 1 (without that file) now hashes to `0af5143f711e2817bcdbdf533c3bf87dd840f8c8`. The app was again not started by the reviewer. `cargo fmt --check` and both clippy runs clean; `cargo test -p tabula-desktop`: 72 passed, 1 ignored; both scripts pass `node --check`.

| Finding | State |
|---|---|
| S1 unusable value | **Fixed.** The value is trimmed. One that does not parse ends the app before Tauri starts; a missing second monitor or `x,y` on no monitor ends it at the top of `setup`, before the store and the window. Each prints one line to stderr and exits with 1. The decision (`WindowAt::parse`, `place`) is unit-tested for every case, with scaling, screen edges and extreme numbers. The exit itself has no automated test; the author measured it for `nonsense` |
| S1 render check | **Fixed.** The app's stderr is passed on. After a refusal the script still waits its 15 s before it fails, with the reason already printed |
| S2 consoles | **Fixed.** All three helper calls in `perf.mjs` have `windowsHide: true`; the app's `spawn` does not, with a comment saying why |
| M1 hidden window in the render check | Open, to be checked in the next run |
| M2 second starts | `perf.mjs` now checks before every start; the rest is documented |
| M3 unknown primary monitor | **Fixed**, tested: refused |
| M4 taskbar button | **Fixed** by `set_skip_taskbar(true)` after the window is shown; the button may appear for a moment. The tray icon stays |
| M5, M6 documentation | **Fixed** |

**Gating** is the same `state::DEV` constant as for the other switches, and `docs/DEVELOPMENT.md` now says that debug builds carry them. A new production build (`--release --no-default-features`) **does contain text of the refusal** (`no monitor for`, and `TABULA_WINDOW_AT`, which that message begins with), unlike the first version in section 1: the value is now carried into `setup`, and the optimiser no longer removes that branch. It is dead code: `Dev::from_env` returns the defaults on the constant before it reads any variable, so the value is always `None` and a production build cannot be steered. Harmless; no change required.

**Reported by the author, not repeated here:** `nonsense` gave the message and exit code 1 after 192 ms, without a window; `"second "` left the foreground window unchanged and opened on the second screen.
