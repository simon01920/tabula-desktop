# QA review: the logo as app icon, and the animated start

Date: 2026-12-30. Reviewer: independent Opus QA (wrote none of the reviewed content).

**VERDICT: PASS WITH CONDITIONS** (C1 to C3).

**FIDELITY: high.** It is the mobile start: same mark, same proportions, same swipe, same light running down the three tiles, same hand-over.

**MOTION: good craft, spoiled by the first tenth of a second.** On a dark system the window flashes white before anything else (C1).

## 1. Reviewed content

26 uncommitted paths on base `3ad6680`, branch `feature/launch`, unchanged at the end; built from a copy with its own identifier and port. SHA-256 over the sorted list (`<blob of the raw bytes>  <path>`, LF): `0d7ed608a1979add7d19999ad65e60154ed5343da611aba792efa21c3352394a`

## 2. Method

- Release builds with the development switches, of this branch and of its base. The real window was recorded from the screen, every 30 to 60 ms: 14 starts of the new build in all, 5 of the base.
- The system stood in dark and was not switched, because that is the owner's own setting. The light page was recorded by telling the web view to prefer light. **The light window colour from the registry was checked in the code only.**
- Entrance measured frame by frame in the page; the tile loop read at fixed times.
- Six timed starts of each build, new and existing profile, in turn.

## 3. Conditions

**C1. White flash on a dark system** (`src-tauri/src/lib.rs`). In 9 of 9 checked starts the whole window is white for one or two recorded frames, about 60 to 140 ms after it appears; then it takes its dark colour. The base was white for about 0.9 s, so this is ten times better, but it is still the brightest thing the student sees, every time. The colour given to the window is painted only once the window handles its first message, and until then Windows shows white. The implementer's sequences start after that moment.

*Fix, to be tried:* keep the window hidden or cloaked until the launch page has painted its first frame, with a time limit of about two seconds so that a window always comes. This would also:
- remove the plain empty window that now stands for about 0.9 s before the logo appears;
- remove the wrong colour when the app's own theme differs from the system's (section 5);
- make the registry read unnecessary, and use one way on Windows and macOS.

The price is that nothing shows during that time. Test whether the web view paints while hidden; cloaking (a window that draws but is not shown) is the safer of the two.

**C2. "Loading…" is spoken in English in every language** (`app.html`). The page language is also "en" until the app starts, and then changes while the English word is still there, so a Slovak voice reads an English word. *Fix:* `launch.js` already runs first and reads the stored settings. Let it pick the language by the same rule as the app and set both `lang` and the name from a table of 13 words, taken from the mobile catalogue (`shell.loading`), with a test against that catalogue. The element does not exist yet when the script in the head runs, so set the name from a second small file placed right after it.

**C3. "Today drawn" is later, and two documents disagree about that.** `PERFORMANCE.md` says the time until Today is drawn **and** usable must not grow. DESIGN_SYSTEM §3.5 says the animation gives way if the app is ready first; the code waits for the swipe, as the phone does.

| Median (range), ms, PC partly busy | Base | New |
|---|---|---|
| Existing profile: usable | 1827 (1746–1970) | 1800 (1619–2355) |
| New profile: usable | 1858 (1720–1959) | 1761 (1659–1863) |
| Existing: everything at rest | 1834 | 2486 |
| New: everything at rest | 1865 | 2465 |

**Usable is not later.** Today at full strength comes about 0.28 s after "usable", the last panel after 0.32 s, and the script clears up at 0.4 s, which the last rows include. So Today is fully drawn about 0.2 to 0.25 s later than before. On this busy PC that is just over the 2 s target; at the implementer's calmer figures it is far below it. **I would accept it**: the content is readable from about 0.15 s on. But the owner's rule must then say "usable must not grow; fully drawn at most 0.3 s later", and DESIGN_SYSTEM must say that the swipe is finished first. Cheaper, if wanted: 0.15 s per part and 0.03 s between them saves about 0.1 s.

## 4. Fidelity to the phone

| Part | Phone | Here |
|---|---|---|
| Mark | 96, corner 22.37 % | same |
| Bar | 620 × 170 of 1024, slanted, −3° | same place and slant |
| Swipe | 0.3 s, ease-out, from the leading edge | same curve, along the bar's own tilt |
| Tiles | 0.15 s rest, 0.35 s change, one after the other | same: full light at 0, 0.5 and 1.0 s; loop 1.5 s |
| Name | 16 under the mark, bold, blue | same, in Inter |
| Hand-over | 0.2 s fade; a cut with reduced motion | same |
| Square | flat blue on the phone's screen | the icon's gradient: right, it is the current icon |
| Background | plain system colour | the window's own backdrop: right for this app |

The loop is seen only when loading takes longer; on this PC the swipe is all one sees. That is the phone's rule too.

## 5. Motion

- **Entrance:** sidebar at 0, title bar 0.04, page 0.08, panel 0.12 s; each 0.2 s with the house curve, opacity and 6 px. At rest at 0.32 s. Longest frame 23 ms, no long task, layout shift 0.01. A click and a shortcut during it work. It never comes back on navigation.
- **It feels right:** it follows the reading order and does not perform.
- **The first-ever start.** The swipe is about half done in the first frame that shows it, so the eye gets two or three positions instead of a movement. Mild, and it happens once per computer. The animation starts before the first frame reaches the screen. *Fix:* start it from `launch.js` two animation frames after the page is ready; cost about 30 ms.
- **Theme chosen in the app against the system's:** a dark window for about 0.9 s, then a bright page. Not a mistake, but ugly for those who chose it. Acceptable only until C1, which solves it.
- **Registry read:** correct, read-only; if the value is missing or unreadable, light is assumed. `windows-registry` is MIT or Apache-2.0 and was in the tree before.
- **macOS: this route has never been run.** Nothing here says that it works.
- At 400 % zoom in the smallest window the mark is cut at the top. Nothing is lost.

## 6. Icons

| Where | Result |
|---|---|
| `.ico` | 16, 20, 24, 32, 40, 48, 64, 128, 256, all with transparency. Up to 32 redrawn on whole pixels: clear even at 16, on light and dark. 40 and 48 are the picture itself and a little soft; 48 would gain from the redrawn form |
| `.icns` | 16, 32, 64, 128, 256, 512, 1024, with the double sizes |
| Taskbar | seen: the logo, clear |
| Window | its small and large icon are both the 32 px picture, so title, tray and small taskbar scale that one; the fine 16 to 24 px versions serve only the Explorer |
| Tray | **not seen**: Windows put it into the hidden part. It uses the same 32 px picture |
| Alt+Tab | **not seen**: my attempt switched windows instead of showing the list |

**macOS grid, not done.** The artwork fills the whole square and has its own round corners. Apple now asks for a square, unmasked 1024 picture in layers and rounds it itself (HIG, App icons). Needed: the square original through Icon Composer on a Mac. Until then the icon would look larger than its neighbours in the Dock.

## 7. The rest

| Check | Result |
|---|---|
| Reduced motion | mark at rest with its three shades, no animation at all, no entrance, a cut |
| Content policy | unchanged and strict; the theme script is an external file; no violation in the render check |
| 200 % zoom | complete and centred |
| Inter in `static/fonts` | same file as reviewed before; still the font used for title, sidebar and numbers; its licence lies beside it in the build |
| Brand statement | present in NOTICE and beside both sets of artwork, with the year and all rights reserved. **The PROVENANCE row leaves out the year**: add it |
| The owner's name | only in those three kinds of place; nowhere else in the change. UTF-8 intact |
| `TABULA_LAUNCH_HOLD` | works; ignored in a shipping build like the other switches (debug builds and `dev-switches` only). **Not in `docs/DEVELOPMENT.md`**: add the row |
| Gates | frontend passed (27 of 27); Rust for the app passed (58, 1 ignored); render check passed, with its new launch part. No built program disappeared |

## 8. Ranked findings

1. C1, white flash and empty window before the logo.
2. C2, the loading name in 13 languages.
3. C3, the rule for "drawn" and the sentence in DESIGN_SYSTEM.
4. First-ever swipe starts too early.
5. Tray and window use the 32 px picture; look at both by eye.
6. PROVENANCE year; DEVELOPMENT row.
7. macOS icon and start, before the first Mac build.
