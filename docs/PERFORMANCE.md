# Performance

The one place for measured numbers. Targets: [ARCHITECTURE.md](ARCHITECTURE.md) §9 and [specs/RELEASE_TEST_MATRIX.md](specs/RELEASE_TEST_MATRIX.md) §3.

**No target has passed yet.** The matrix lets only a PHYSICAL run on the low-end reference PC pass a target. Everything here is from a fast development PC, so "met" below means "met on this PC": early evidence, not a result.

**Start-up animation: the owner accepted about 0.35 s later to usable at a cold start (decision of 2026-12-30).** The app waits for the swipe of the logo (0.3 s); the fade and the entrance then run while it is already in use. Opening the window from the tray plays nothing. From process start, 2026-12-30, PC in use, unfocused window on the second screen:

| Web view data | Without: Today there | With: usable | With: fully drawn, entrance over |
|---|---|---|---|
| existing | 1.32 s (1 start) | 1.68 s (3 starts, 1.66–2.11) | 2.09 s (2.06–2.52) |
| new (first start ever) | no comparable figure | 2.51 s (3 starts, 2.05–2.60) | 2.92 s (2.46–3.00) |

Few starts on a busy PC: early evidence. On the first start ever the wait is longer than the swipe: in one start Today was ready 0.86 s before it could be used.

**What the launch covers.** It waits for Today, the week, the subject list and the font, however long they take; the code and data of the other views are loaded behind it and never waited for. Release build with the switches, `secondary`, same PC, a later and busier hour, existing web view data, 2 starts each: usable after 1.87 and 1.98 s without this loading, 1.84 and 2.14 s with it, the spread of one case being up to 0.3 s. **Two starts per case cannot show "no slower": a loss below about 0.3 s would not have been seen.** First opening of a view, from click until its text no longer changes (first start ever included, 3 starts each):

| View | Without | With | |
|---|---|---|---|
| Timetable | 124–147 ms, in two steps | 73–95 ms | complete in its first frame |
| Tasks | 39–52 ms | 38–40 ms | complete in its first frame |
| Exams | 48–60 ms | 43–51 ms | complete in its first frame |
| Absences | 38–41 ms | 33–37 ms | complete in its first frame |

The measured benefit is the Timetable; for the other views the times overlap, and what they gain is the complete first frame.

No layout shift in the 1.5 s after the take-over, with or without. The kept answers are about 60 KB as text for `secondary`, without the short forms of its 30 lessons; at most 200 answers are kept, and every write, a new day and coming back from the tray empty them; they are then loaded again when it is quiet. In the tray the window asks for nothing.

## Machine

AMD Ryzen 7 3700X (8 cores, 16 threads), 32 GB RAM, displays at 60 Hz and 143 Hz (the harness does not record which one held the window), Windows 11 Pro build 26300. Measured 2026-12-30. The PC was in use and other builds may have run.

## Method (`scripts/perf.mjs`)

- Release build with the cargo feature `dev-switches` (in `target/perf`), sample data `secondary`, clock started at the in-lesson instant of the scenarios and running, zone Europe/Bratislava. The feature is off by default; a test fails if a bundle configuration, workflow or default feature turns it on, and such a build says `[DEV SWITCHES]` in its window title.
- **Window:** the figures below come from a focused window on the default screen. Since then the script opens it unfocused on the second screen (`TABULA_WINDOW_AT`), whose refresh rate and scale may differ: measure again before comparing.
- **Start:** from spawning the process to the app printing that it first answered `today` (`TABULA_PERF=1`), which **excludes drawing**; a second measure waits for the Today card to be painted (below). "New web view data" uses an empty WebView2 folder; "existing" reuses one. **Neither is the cold start of the matrix** (first launch after a reboot): the OS file cache was warm.
- **Memory:** 60 s after the start. The app process and every `tabula-desktop`/`msedgewebview2` process descended from it (7 processes), found through parent process IDs. Private working set is counted page by page (`QueryWorkingSet`); private bytes and working set come from `Get-Process`. Working set counts shared pages once per process, so its sum overstates.
- **CPU:** processor time of the same processes over the following 60 s, as a percentage of one core. Window shown, tray running, no debug port.
- **Views and commands:** over the WebView2 debug protocol: all four views, then 200 view switches, then 200 calls each of `today`, `timetable_week` and `search`, timed in the page (bridge and database, no drawing).
- 5 runs of each. Medians, with the range of the runs.

## Results

| Measure | Median (range) | Target | On this PC |
|---|---|---|---|
| Start to Today **drawn**, new web view data (with debug port) | 1.20 s (1.17–1.26) | cold start < 2 s | met, but not the defined cold start |
| Start to first `today` answer, new web view data | 1.31 s (1.22–1.63) | cold start < 2 s | met, but drawing excluded |
| Start to first `today` answer, existing web view data | 1.60 s (1.28–1.77) | cold start < 2 s | met, but drawing excluded |
| Idle memory, private working set | 87 MB (85–88) | < 250 MB | met |
| – of which the app process | 5.4 MB | none | no target |
| Idle memory, private bytes / working set | 184 / 369 MB | none | no target |
| Idle CPU, one core | 0.79 % (0.61–1.15) | none | no target |
| Memory after all four views | 102 MB (101–102) | < 250 MB | met |
| Memory after 200 view switches | 149 MB (146–190) | < 250 MB | met |
| `today`, p95 | 3.3 ms (3.0–3.5) | none | no target |
| `timetable_week`, p95 | 4.2 ms (3.6–16.4) | none | no target |
| `search`, p95 (worst call 55.6 ms) | 3.1 ms (3.0–5.9) | < 50 ms to rendered results | met for the query only: M0 has no search view, and the fixture is tiny |
| Release executable (shipping build) | 13,165,568 bytes | none | no target |

**Where the figures come from.** All but the "drawn" row and the executable size are the independent re-measurement in [reviews/2026-12-30-w9-performance.md](reviews/2026-12-30-w9-performance.md) §2 (5 runs, 3 for the empty page; the PC was at about 40 % load). They were taken before the watchdog stopped ending on silence, which does not change how often it looks. The "drawn" row is a later run of the script on the same PC, idle: the same run's starts to first answer were 1.09 s (new) and 1.05 s (existing), which shows how much this PC's load moves the figure.

**"Start" and drawing.** The "first answer" rows end when the app has answered `today`; nothing is drawn yet. The "drawn" row ends two animation frames after the Today card appears, asked from outside over the debug port without touching the interface; one of its 5 runs attached after the card was already there, so that sample is an upper bound. "Input accepted" is not measured.

**Memory is the private working set unless it says otherwise.**

**Memory over many view switches.** A 2,000-switch run (QA): 191–195 MB after every 200 switches, 144 MB after a forced garbage collection and 142 MB a minute later, with the script heap at 4–11 MB and 117 elements throughout. A plateau, not a leak: memory the browser engine keeps for reuse.

**Idle memory and CPU.** The app process uses about 0.05 % of a core and 5 MB, so the 5-second time-zone check is not worth changing. An earlier review measured 72 MB with a placeholder page and 85 MB with the real interface. **The cause of that difference is unknown:** an empty page (`about:blank`) in the current build also uses 85 MB. To find out, measure the placeholder build and the current one back to back with the same script and compare per process. CPU is only partly explained: 0.79 % with the interface against 0.53 % with an empty page. The watchdog first looked every 5 s and raised idle CPU from a median of 0.63 % (3 runs without it) to 1.19 % (5 runs); it now looks every 30 s.

## Measured by earlier workstreams

| What | Figure | Source |
|---|---|---|
| Search, database time only, 10,000 texts of 200 words, ordinary queries | p95 7–16 ms, worst 19 ms | [reviews/2026-12-30-w3-store.md](reviews/2026-12-30-w3-store.md) §R.4 |
| Same, 1,000 texts of 2,000 words | p95 19–49 ms, worst 54 ms (two very common words) | same |
| Hostile query (eight very common words) | p95 52 ms and 118 ms on the two sets | same |
| Open after a kill with the search index behind, 10,000 texts | 114–236 ms; the index catches up in the background in 5.5–7 s | same, re-review |
| Editor, key press to paint, 10,000 words and 10 tables, **145 Hz** display | p95 6.4 ms in a paragraph, 5.3 ms in a table (target < 16 ms). Not shown for 60 Hz | `spikes/editor-crdt/REPORT.md` (T15) |
| Table of 625 × 8 cells, debug build, 120 keys in a middle cell, processor about 90 % busy | p95 22.7 ms (before N6: 163 ms). Longest frame: row inserted 22–44 ms, column deleted 81–97 ms, equal widths 13–75 ms. **Column inserted 111–163 ms (before: 430): a known miss of the target of 100**, accepted for now; measure it again in N9 with a release build | 2027-01-01, N6 |
| Editor, 10,000 blocks | p95 44–89 ms: **misses** the 16 ms target; opens in under 0.5 s | same, extra probes |
| Spell-check on and off, 10,000 blocks, debug build, about 45 marks in the window, processor 57–100 % busy with other work | **Key press to paint, p95: on 132–143 ms, off 113–138 ms** (two runs of 600 keys each way in turns; every fifth key after a pause of 0.3 to 1.5 s; p50 on 87–97, off 78–86). Processor time of the page for a key while typing on: on 59 ms (50–79, twelve rounds of 40 keys), off 61 ms (51–68, four rounds): no difference. What is left is the one update that draws the marks, about 55 ms at the earliest 1 s after the last key: a key that comes just then waits for it. Both are far from the target of 16 ms for the reason in the row above | 2027-01-02, N11; `SPELL_SPEED=1 ONLY=spell node tests/render-check.mjs` |
| Editor save acknowledgement, full sync, SSD | p50 4.0 ms, p95 8.7 ms | same |

## Not measured

macOS; Windows on ARM; the low-end reference PC; a real cold start after a reboot; "input accepted" at start (the time until Today is drawn is measured, see the table); a 60 Hz display on purpose; an installed build from the installer; a large real database (the matrix's typical set); memory after 30 minutes of use; minimised or hidden-window CPU; keystroke latency in this app (no editor in it yet).

## Rerun

Windows, repository root, every Tabula Desktop closed, PC otherwise idle:

```
node scripts/perf.mjs                       # builds both executables, about 25 minutes
node scripts/perf.mjs --skip-build --only=idle
```

Parts: `start`, `idle`, `blank`, `views`. Raw samples go to `.work/perf/raw.json` (not in git; each run of the script overwrites it). The 1,000-switch and 2,000-switch runs were one-offs (the second by the reviewer) and are not in the script.

## Backlinks, 5,000 pages (2027-01-02)

`page_backlinks` of one page among 5,000 (command with its answer as JSON, no bridge or drawing), median of 21 calls, worst in brackets: 200 pages linking to it **0.6 ms** (1.7), all 4,999 linking **18 ms** (24). Development PC, optimised build with debug assertions, link rows written straight into the table; reading the links out of 5,000 notes is not in this figure (KI-56). Repeat: `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release -p tabula-desktop backlinks_of_5000 -- --ignored --nocapture`.
