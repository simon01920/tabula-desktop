# QA review: W5 planner commands and W7 tray

Date: 2026-12-30. Reviewer: independent Opus QA (wrote none of the reviewed content).

**VERDICT: REJECT** in the first round, for one small error in which lesson a task belongs to (B1); **PASS after the fixes, see section 7**. Sections 1 to 6 describe the first round.

## 1. Reviewed content

Uncommitted working tree over `b4c6259`: `apps/desktop/src-tauri/**` and `apps/desktop/src/lib/**`, 65 files. SHA-256 over `<blob>  <path>` (list in section 6, LF): `3a929d98c9c4ad02cdbf4e0ba960369e51e7eaef75d3b946c4e28290fbaa2b96`. `Cargo.lock` was reviewed at blob `cd60ac5a`; another workstream changed it later.

## 2. Method

Runtime tests used a snapshot of these files with the committed core and store, built with the production page protocol (debug and release) and a separate app identifier, so no real profile was touched. Commands were called through the real web view.

## 3. Results

| Check | Result |
|---|---|
| Scoped gates in the working tree | pass; 10 tests. Same tests pass in the snapshot |
| Five scripted instants | 5/5: state, current, next, time left and time to next equal `scenarios.json` and `now-next.json` |
| `timetable_week` for 2026-10-13 and 10-20 | 30 + 30 lessons equal the mobile results: times, instants, subject, status, room, teacher, span, period number. Week B, then week A; cancelled, changed, added and two-period lessons present |
| Missed lesson (`university`) | three lessons with the badge `absent`; the detail says absent; 7 absences in the summary |
| Badge order | the code pushes cancelled, absent, exam, tasks, change: the mobile order |
| Hostile arguments, about 40 calls | no panic, app alive afterwards. Years 1 and 9999, also with weeks starting on Sunday; 1 MB strings (under 90 ms); quotes, operators, null character, emoji; negative and huge limits. No path or user name in any answer or log |
| Writing | no command can change planner data. Each gets shared access; only `search` touches the store, to read. Index, backup and closing are done by the app itself |
| Development switches | release build: ignored when set (real profile opened, no fixture). None of the variable names or fixture paths is in the binary |
| Capability and policy | nine `allow-*` entries, no core permission. `tauri.conf.json` unchanged |
| Store | opened once. A second start exits 0 and opens nothing. Closed on window close, on Quit and on a simulated end of session (`WM_ENDSESSION`): the WAL file is gone afterwards |
| Daily backup (untested by the author) | works: one file after a minute, in two release runs |
| Start after a hard kill | opens with all data |
| Tray menu | now line, next line (both disabled), separator, Open Tabula, Quit. **Open restores a minimised window; Quit exits 0** |
| Closing the window | the app quits, tray included. Right for M0: the design keeps the tray only when reminders are on |
| Sleep, simulated by suspending the process for 25 s across a lesson end | new text 0.1 s after resuming |

**Idle cost** (release, secondary data, window shown, placeholder page, one run of 90 s):

| | Result |
|---|---|
| CPU, all 7 processes | 281 ms in 90 s, about 0.3 % of one core |
| of which the app itself, tray clock included | 47 ms, about 0.05 % |
| Private working set, all processes | **72 MB** (app 5 MB); target below 250 MB |
| Total working set, shared pages counted repeatedly | 357 MB |

Reading the clock every 5 s is cheap enough. The memory figure is for an almost empty page; the real interface will add to it.

**Binding test, tried on a copy.** It fails for: missing wrapper, wrong answer type, command missing in the capability, command missing in `build.rs`, new field in Rust, missing binding file. It does **not** fail for two cases, see S2.

**Can data be stale?** Not in M0: nothing else writes. The date and the lesson state are worked out again for each call. Reload after every write once writing exists; the code says so.

## 4. Findings

### BLOCKING

| # | File, line | Problem | Fix |
|---|---|---|---|
| B1 | `commands/views.rs`, `work_of_day` (`link_elsewhere`) | The comment says "the matching rule of the mobile app", but the result differs. Mobile rule 2 (`LessonWork.swift`): if the linked occurrence does not exist, the task goes to the first lesson of its subject on its due date. Here the task is kept off whenever the linked *lesson record* is alive. Test: a physics task due 2026-10-22 and linked to the physics lesson of 10-29, a holiday. Mobile shows it on 10-22; the desktop shows it on **no lesson**, so its badge and its line in the lesson are missing. | Ask the resolver whether the linked occurrence takes place on `link.date` (cancelled counts as existing); only then keep the task off. Add this case as a test. |

### SHOULD FIX

| # | File | Problem | Fix |
|---|---|---|---|
| S1 | `commands/views.rs`: `work_of_day`, badge order, `active_timetable` | These are mobile rules, and ARCHITECTURE §2 says `src-tauri` must not contain school rules. The second version already differs from the first: B1; exams of one lesson are not sorted (mobile: start, title, ID; seen in the test); `active_timetable` breaks ties by ID, mobile by name and then ID. | Move them to `tabula-core` (for example `lesson_work(...)` and `active_timetable(...)`) with cases for each rule, before W6 relies on them more. Until then correct the two orders here. Skipping archived timetables is a desktop addition: say so in the comment. |
| S2 | `commands/tests.rs`, end | "Nothing is granted beyond them" is not checked: adding `core:default` to the capability passes. A wrong argument name in `commands.ts` passes too. | Parse `main.json` and compare the whole `permissions` array and `windows` with the expected list. For arguments: let the macro also return the names and look for them in the wrapper. |
| S3 | `tray.rs`, texts | A menu text treats `&` as the mark of a shortcut letter (documented by the menu library). The subject "R&D" would lose its `&`. | Double every `&` for the two menu lines, not for the tooltip. |
| S4 | `tray.rs:71-72` | The limit counts characters; Windows counts UTF-16 units and needs one for the end. 127 emoji are 254 units, so the text is cut in the middle of one and has no end mark. | Cut at 127 UTF-16 units on a character boundary. |
| S5 | `tray.rs:17-18` | "a changed time zone [is] seen at most this late" is wrong: `jiff` caches the system zone for 5 minutes. The same holds for all commands. | Correct the comment, or accept 5 minutes and say so in the state file. |
| S6 | `tray.rs:156-159` | If the data cannot be opened, the loop ends and the menu shows "…" twice for good. | Set a fixed text such as "The data could not be opened" before returning. |
| S7 | `lib.rs`, setup | The window is created before `AppState` is managed. A command that arrives in between would be rejected with a developer text. Not seen on Windows, because setup holds the main thread. Also, an error from `app_local_data_dir()` ends in a panic that a release build does not show. | Open and manage the state first, then create the window; send the path error to `fail_to_start`. Close the store there before exiting. |

### NOTES

- N1. Arguments of the wrong type are rejected with a plain English string from Tauri, not with `CommandError`, although `commands.ts` says every rejection carries one. Correct the comment or convert it in one wrapper.
- N2. When a linked occurrence takes place in a week that is not shown, mobile shows the task in both weeks, because it looks only at the shown days. The proposed fix shows it once, which matches the stated aim "at most one". Record the difference.
- N3. Tray text is English only, and weeks start on Monday unless set. Both are marked in the code and fine for M0.
- N4. A hard kill of a fixture run leaves `tabula-fixture-<pid>` in the temporary folder. Development only.
- N5. New dependencies are justified: `jiff` (time zones, already used by the core tests), `getrandom` (device ID). Both permissive; cargo-deny passes.
- N6. Release binaries contain source paths of the build machine (known from the W0 review, due before M4).

## 5. Not checked

- Real sleep and a real log-off; both were simulated. A changed system time zone (read in the source only).
- macOS, Windows ARM64, an installer.
- The look of the tray menu and tooltip, and S3 on screen: opening the menu by script worked only sometimes, also with ordinary data, which I put down to Windows foreground rules. S3 and S4 come from reading the libraries.
- The pages in `src/routes` (W6).

## 6. Files

```
466326bc9cfd32b41047674dfc24f6c6b2711ea0  apps/desktop/src-tauri/Cargo.toml
0f7bedc1b5819069c649ae0dce0fbeca0634d828  apps/desktop/src-tauri/build.rs
403871b6a9b929060a310f57452aee9549586539  apps/desktop/src-tauri/capabilities/main.json
dbb3d6b8f2cd2f2067ca29199adc059d9c09af5a  apps/desktop/src-tauri/icons/128x128.png
1506dd07b4b4bb43bbc7c588407dacb3645ee41c  apps/desktop/src-tauri/icons/128x128@2x.png
0d2a88373a05d6a2c221c7895ff135e5b4ec040d  apps/desktop/src-tauri/icons/32x32.png
60439266e5441937a488652b79eb25f86302cb97  apps/desktop/src-tauri/icons/icon.icns
3875f512995df4eb65fd0bf4fa63867c7907212e  apps/desktop/src-tauri/icons/icon.ico
3dd09ecb7257b5bc52983c0b0aa2de6dea5e1c22  apps/desktop/src-tauri/icons/icon.png
a592dad5c45efa195f7887950089815b37d19b2e  apps/desktop/src-tauri/permissions/autogenerated/absences.toml
6ef3c4a5202f704be3f8c41ba5c3db24f417519e  apps/desktop/src-tauri/permissions/autogenerated/app_info.toml
969f11034edae6962655928e7fcb6e3dc1f4efca  apps/desktop/src-tauri/permissions/autogenerated/exams.toml
d1288a55139e799dacf17e2830eee05a32f36c0c  apps/desktop/src-tauri/permissions/autogenerated/lesson_detail.toml
fb87b9ace298972781be13422615791f38ae58e7  apps/desktop/src-tauri/permissions/autogenerated/library.toml
8082d9eace9e31c4133b80192c107647d8770cac  apps/desktop/src-tauri/permissions/autogenerated/search.toml
fa0e6ffcfc0d2dea39715dbcfa72ece65bd064f0  apps/desktop/src-tauri/permissions/autogenerated/tasks.toml
8b38a2b9128dcaa9045d4408dd2f169f0d293348  apps/desktop/src-tauri/permissions/autogenerated/timetable_week.toml
5fe15d9162e10be605903cb7b7659a54def86ded  apps/desktop/src-tauri/permissions/autogenerated/today.toml
0704aca4f90fde858633bc455503c8ff7ddbcba4  apps/desktop/src-tauri/src/commands/mod.rs
079bceef93cedd98ca5a27a616964aefa5bfd2b8  apps/desktop/src-tauri/src/commands/tests.rs
2740397db59425fa86728f52cdb97ddcdb72e74e  apps/desktop/src-tauri/src/commands/types.rs
c8720ebd4fb8b9e5d58ce170ac6f18dd50a49e5a  apps/desktop/src-tauri/src/commands/views.rs
b3f378b0982bb769892f5df68ff6752b58b99cdb  apps/desktop/src-tauri/src/lib.rs
e3141f5d2d29e2a762480e3315592e1721fd47f9  apps/desktop/src-tauri/src/main.rs
48571cfeb3fe3c77f79d1a5f720470ba89fa3369  apps/desktop/src-tauri/src/state.rs
42b6e004c7107994d0b5968ea23c1d8887445233  apps/desktop/src-tauri/src/tray.rs
1e8f34efed415f5e23a0125f52eb4cb111bb3b51  apps/desktop/src-tauri/tauri.conf.json
d04c756a675a902ca04439ae41ea252ccbfe0b24  apps/desktop/src/lib/bindings/AbsenceAnswer.ts
db7700c6a1997d0d667deccb2ba2cd4966bbaabd  apps/desktop/src/lib/bindings/AbsenceGroupView.ts
6bbebbd47f5040bb4b34df2772e13e32da5bb199  apps/desktop/src/lib/bindings/AbsenceLevel.ts
f10333681dafd32bf49137bc1cd9c86be5762adc  apps/desktop/src/lib/bindings/AbsenceSummaryView.ts
8ebeb635c90bb280cfae8f6f4c680c2eeb96cfdd  apps/desktop/src/lib/bindings/AppInfo.ts
82ebb12498cd4268fdc3d086690e2c9fd87df01b  apps/desktop/src/lib/bindings/Badge.ts
3e4208791f5c5b3e3ab09ac8942be208dc0ce582  apps/desktop/src/lib/bindings/CommandError.ts
067560b9907d40500fa83a5d57f21e80c8c3b1d7  apps/desktop/src/lib/bindings/DayView.ts
b0accb428193210cee92f8b8717ecf88da10f302  apps/desktop/src/lib/bindings/ErrorCode.ts
88ab4f1aebafac1d47b1532e78dfe1c8b1bf40c3  apps/desktop/src/lib/bindings/ExamPeriodView.ts
0b37f27e375521b58819fae0ab9de3202abeb03d  apps/desktop/src/lib/bindings/ExamView.ts
4623d86839bb90c588e04cfa109dd93436a3101b  apps/desktop/src/lib/bindings/ExamWeekView.ts
70f1117d9db63609e9b150f7d2db9b0206612d1e  apps/desktop/src/lib/bindings/Exams.ts
4661b4119b1a740df7452c61e9eb81dd06652469  apps/desktop/src/lib/bindings/GradeView.ts
9043a14f921fc34edbe04383f4a14b3e4e3cd977  apps/desktop/src/lib/bindings/Grades.ts
b2400315be263eccfbb2b10c7719c236019e5be9  apps/desktop/src/lib/bindings/Group.ts
40c92b2f354a851f6586f448aa7586bec093850a  apps/desktop/src/lib/bindings/LessonDetail.ts
b7e31f0aa7c2ca9ae9505579847ef1ba627f3190  apps/desktop/src/lib/bindings/LessonView.ts
44b1f35949c75d45a32b908ba326fc9193f11d24  apps/desktop/src/lib/bindings/Library.ts
2f4f54ea92052a6efed930000241b517c46ca5df  apps/desktop/src/lib/bindings/LibrarySubject.ts
3903d1ca3606eb6db8f38230afcf0af3ebc08afd  apps/desktop/src/lib/bindings/PeriodView.ts
1c6d791dd56b355bee1071d442ae2609039624d1  apps/desktop/src/lib/bindings/RotationKind.ts
c580dc2545233daf85d2e048517fba5c24d68df4  apps/desktop/src/lib/bindings/RotationView.ts
8d5eaa575b41f8a3d8cb07fa7ad7f958a7e80a89  apps/desktop/src/lib/bindings/SearchAnswer.ts
90ae6734ca2341c520657e7990de33b12cc63970  apps/desktop/src/lib/bindings/SearchHit.ts
671bc408ea403bcced818e1c2c63128f12d8ed14  apps/desktop/src/lib/bindings/Segment.ts
5ee7d7557f1acd394cd7566148eaf87f03f72e4d  apps/desktop/src/lib/bindings/SubjectAverageView.ts
0c51c58359ad109e1fe112a4a847055bd3c66e74  apps/desktop/src/lib/bindings/SubjectView.ts
551434435f9430d7aa4dd51747b70acffb465e8f  apps/desktop/src/lib/bindings/TaskGroupView.ts
d58e09d0a5438d2077ab2a8009a8cd7fb2655e36  apps/desktop/src/lib/bindings/TaskList.ts
8a5bca608f95d515087d3f3762a59281ec363627  apps/desktop/src/lib/bindings/TaskView.ts
2f707b0b1efeafc66e0e78c8d79e285836b5a4fd  apps/desktop/src/lib/bindings/TimetableRef.ts
9e0391cd77f78557123ca8d1ec68aae483e658f7  apps/desktop/src/lib/bindings/Today.ts
611fc888608673142cd2a1feb3989898645e6395  apps/desktop/src/lib/bindings/TodayState.ts
b0621eb48bba8d566df81708de322d69c5fa4bda  apps/desktop/src/lib/bindings/Urgency.ts
f92147f01ee43b6a08c1f294e67c000baeffdce5  apps/desktop/src/lib/bindings/WeekAnswer.ts
a903a1e927a1fb1c87631685f9004093e3ae1653  apps/desktop/src/lib/bindings/WeekView.ts
0f65fdca8343a55c47b0cc6ced51a9ec6fe96842  apps/desktop/src/lib/commands.ts
```

## 7. Re-review (2026-12-30)

**VERDICT: PASS.** No blocking finding. The app now calls new functions of `tabula-core` that are not committed yet and are with their own reviewer: commit the core first or together.

Content: 65 files (`apps/desktop/src-tauri/**`, `src/lib/commands.ts`, `src/lib/bindings/*`), working tree over `0c8735f`; SHA-256 over `<blob>  <path>` (LF, sorted by path): `5222e0f88a1159a1547cf299714ece5d512b2f306a80052dd00c29666941c0b0`. Changed since the first round: 

```
a46ae991f4a8da76de0a529217278674552b002f  apps/desktop/src-tauri/Cargo.toml
36ea61b70c83a3b5f526f9f8556f867017adf909  apps/desktop/src-tauri/src/commands/mod.rs
537a77ac5adcd13d933ee154591159364c885fbf  apps/desktop/src-tauri/src/commands/tests.rs
7b5634c4b7bc6e2a273488884bdf6f2dad82d319  apps/desktop/src-tauri/src/commands/views.rs
ef502eff2f4ccefc77959376fdd30dcf144a42c3  apps/desktop/src-tauri/src/lib.rs
d7f060f5766857af53b2e4dd5a946a44326c09d4  apps/desktop/src-tauri/src/state.rs
54e43f3c3eb800fd0d24ad4a581eceb3000bb4b0  apps/desktop/src-tauri/src/tray.rs
dafc5db0647c550be6be9a5e41f5cb27414acc04  apps/desktop/src/lib/commands.ts
```

All 37 binding files have the blobs reviewed before.

| Finding | State | Evidence |
|---|---|---|
| B1 linked task | **RESOLVED** | My case through the real web view: the physics task linked to the holiday now appears on 2026-10-22 with the badge `tasks`. The remaining difference from mobile is recorded in parity row P-037 |
| S1 rules in the core | **RESOLVED** here | The app has no matching, badge or active-timetable rule left. Two exams of one lesson now come in the mobile order. The core side was not judged |
| S2 binding test | **RESOLVED** | Fails for `core:default`, for an added `remote` entry, for a wrong argument name and for a wrong value |
| S3 `&` | **RESOLVED** | Seen on screen: "Next: R&D & Dizajn, 10:55 · 214" |
| S4 tooltip | **RESOLVED** | A name of joined emoji and combining accents gives exactly 127 units, well formed |
| S5 time zone | **RESOLVED** | Simulated through the `TZ` variable: the calendar follows after 5.0 s. The tray looks every 5 s, so up to about 10 s there. The system setting itself was not changed |
| S6 unopenable data | **RESOLVED** | Locked store: tray "The data is already open.", window and command say the same. Damaged file: "The data file is damaged."; the file is left as it was. No path in tray, window or answer |
| S7 start order | **RESOLVED** | The state is managed first; the store is closed if the window fails; a path error reaches the dialog |

**Also verified**

- Scoped gates pass, 14 tests. Five instants 5/5, 60 of 60 lessons equal the mobile results.
- `TABULA_FIXTURE=empty` and an unknown name never create or open the real profile. The release binary holds none of the switches.
- A second instance exits 0, creates no folder and leaves the first store alone. Fixture stores are removed on a normal close.
- Capability, policy and `tauri.conf.json` are unchanged. New: `serde_json`, for tests only.
- Idle, release, real interface page with the secondary data, 60 s: **85 MB** private working set for all 7 processes; CPU 391 ms, about 0.65 % of one core, of which the app itself was too small to measure.

**Stale-folder clean-up, attacked on purpose** (debug builds only)

| Case | Result |
|---|---|
| store that is open | kept, still readable |
| junction and symbolic link with our prefix; folder containing a junction | the links go, the target and its file stay |
| `my-tabula-fixture-9`, `Tabula-Fixture-7`, a plain file with the prefix | kept |
| `tabula-fixture-notes`, a folder with other content | **deleted** (R2) |

### New findings

Both concern debug builds only and do not block.

| # | File | Problem | Fix |
|---|---|---|---|
| R1 (should fix) | `state.rs`, `remove_stale` | The lock file is opened and locked for **every** folder in the temporary directory, before the name and the age are checked. For a moment this holds the lock of someone else's store. In a stress test 3 of 300 openings of an unrelated store failed with "in use". This can make store tests of other agents fail at random. | Skip the entry first when the name or the age does not match, then try the lock. |
| R2 (should fix) | same | Any folder that begins with `tabula-fixture-` is deleted after a day. | Require that only digits follow the prefix. |

Notes: a very long subject name makes the tray menu very wide; cut the two lines at about 60 characters. A path error is reported as "could not start its web view"; use a neutral sentence.

**Not checked:** real change of the system time zone, real sleep and log-off, the tooltip as Windows draws it, macOS, Windows ARM64. One answer in my first run came from another reviewer's app on the same debug port; 14 repeats on the five-instant case it concerned were right.
