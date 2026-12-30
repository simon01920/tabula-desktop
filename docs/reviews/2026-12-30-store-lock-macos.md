# QA review: the store lock is released explicitly

Date: 2026-12-30. Reviewer: independent Opus QA. Revision: `185b344` (`crates/tabula-store/src/files.rs`, `tests/store.rs`).

## Verdict: PASS

The explanation fits, the fix is small and safe. The proof on macOS is the running stress workflow; it had not finished when this was written. If a single `InUse` appears there, this review must be reopened.

## Evidence

| Check | Result |
|---|---|
| `cargo test -p tabula-store` on Windows | 49 pass, 3 ignored on purpose |
| Clippy with warnings denied, format | clean |
| Fix removed in a scratch copy | the new unit test fails, on Windows too |
| Own C program on Linux: four threads start processes, 100,000 reopens each | only closing: lock still held 31,498 times with `posix_spawn`, 40,183 times with `fork` and `exec`. With an explicit unlock: **0 and 0** |

Not run: the Rust code on Linux or macOS.

## Questions

**Does the mechanism explain all macOS failures?** Yes, as far as reading can show. All integration tests are threads of one process. A child started by one test copies the open files of every other test, so a test that starts nothing itself is hit as well. `InUse` has one other source on Unix, `require_in_place` (the lock file was replaced). No test does that by chance, and it would not come and go. The error does not say which of the two it was.

**Is unlocking on drop safe?**

| Case | Finding |
|---|---|
| Order in `Store` | `conn`, `index`, …, `lock` last. Rust drops fields in that order, so both connections are closed before the lock is free. The order is the same as before the fix |
| Failure while opening or restoring | the connections are local variables, `lock` is a parameter or an earlier variable: it goes last here too |
| Panic while a connection is dropped | the remaining fields are still dropped, the lock last |
| Moving the `Lock` | a move does not run `drop` |
| `mem::forget` | the lock stays until the process ends: safe side. Not used |
| Copies of the file in this process | an unlock would end the lock for them all. Only the unit test makes one |
| `Reader` | never had the lock. As before, readers may outlive the store |

**Can a child that never runs its program keep the lock for ever?** Not after a normal close: the unlock ends it for every copy. Only if the app is killed, or ends by `process::exit`, in the milliseconds in which a child starts, *and* that child then hangs. Reproduced in C: held while the hung child lives, free when it is gone. The app then says "The data is already open." until that process ends or the computer restarts. No data is at risk.

**Windows:** no harm. The lock is now released before the file is closed. Windows does not promise that closing alone frees a lock at once, so this is slightly better.

**Is a real second instance still reported at once?** Yes. There is one attempt and no waiting, and the unit test checks it with a new holder.

**Is the remaining risk worth a known-issue row?** No. It needs a kill within milliseconds and a hanging child. The comment in the code is enough.

## Findings

BLOCKING: none. SHOULD FIX: none.

NOTES

- N1. `remove_stale` in the app (`state.rs`, fixture folders only) tries the lock of a folder before it looks at its age, and frees it by closing. A second development run that starts at that moment could see `InUse`. Check the age first and unlock explicitly.
- N2. Do not move `lock` up in `Store`. The comment there says so; keep it.
