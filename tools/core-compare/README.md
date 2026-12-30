# core-compare

Compares `crates/tabula-core` with the mobile Swift core on random databases. Run it after every change of the schedule, the planner or the reminders, and after a change of the mobile core. Original code; it calls the public API of the mobile packages by path and writes nothing into that repository.

1. In WSL: `bash tools/core-compare/run.sh 600 1` (number of cases, seed). Needs Swift and Python 3. The first build takes some minutes.
2. Anywhere with cargo: `cargo test -p tabula-core --test compare -- --ignored --nocapture`

Step 1 writes to `target/core-compare/`: the databases, `cases.txt`, `swift.txt` with the results and `zones.txt` with the clock changes that Swift knows. Step 2 computes the same lines and stops at the first difference of each case. It uses the clock changes of `zones.txt`: time-zone data of another age (in 2026 Havana and Casablanca) is no mistake of the code.

Compared: three weeks of days with conflicts and warnings, conflicts of the regular timetable, now and next at the edges of lessons, absences, grades, due next lesson, tasks, exams, absence and badge of each lesson, the active timetable, lesson blocks, clock times, task groups, next tasks, exams, two reminder plans and their difference. Not compared: what mobile does not know (archived timetables), and what is not in the crate yet.

**Expected differences.** Tasks linked to a lesson on another date than their due date are left out of the comparison of lesson work and counted apart: `tabula-core` ignores such a link (DATA_MODEL §5.2), mobile follows it when it knows the linked date. The program gives mobile 110 days, more than any screen, so it finds nearly every linked lesson.
