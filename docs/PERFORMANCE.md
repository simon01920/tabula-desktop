# Performance

The one place for measured numbers. Targets: [ARCHITECTURE.md](ARCHITECTURE.md) §9 and [specs/RELEASE_TEST_MATRIX.md](specs/RELEASE_TEST_MATRIX.md) §3.

**No target has passed yet.** The matrix lets only a PHYSICAL run on the low-end reference PC pass a target. Everything here is from a fast development PC, so "met" below means "met on this PC": early evidence, not a result.

**Start-up animation (decided 2026-12-30, in progress on `feature/launch`): not measured yet.** Before it is merged, measure the start with and without it: the time until Today is drawn and usable must not grow.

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
| Editor, 10,000 blocks | p95 44–89 ms: **misses** the 16 ms target; opens in under 0.5 s | same, extra probes |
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
