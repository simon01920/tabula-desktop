# Review: automatic updates, build step 1

Date: 2026-12-30. Reviewer: independent gate. Reviewed: the uncommitted work in the feature/updates worktree over `2b8efcb`, against [UPDATES.md](../specs/UPDATES.md). The app was not started, no installer was run, nothing was staged.

## Verdict: PASS WITH CONDITIONS

**No way was found to get an unverified byte to the installer.** The defects are in the state machine: it can use the network when the student has said no. F1 to F4 must be repaired before the merge; F5 and F6 before the first release.

## Findings

Paths are relative to `apps/desktop/src-tauri/src/updates/`. The tests named here are new, in `tests/review.rs`. They fail today and are marked `ignore`, so that the gate stays usable; remove the mark with the repair.

### Must be fixed before the merge

**F1. The retry after "offline" ignores the student's choice and metered connections** (`core.rs`, `tick`, the branch on `retry_at`; `download_failed`). It calls `fetch` or `look` directly and never reaches `choose`, which has the checks. This breaks invariant 4 at the top of the same file. Proven, three cases:
- a quiet download loses the network, the student switches automatic updates off, five minutes later the download starts anyway: `no_retry_by_itself_after_automatic_was_switched_off`;
- the same, but the network that comes back is metered (a phone hotspot after lost Wi-Fi, the usual case): `no_retry_by_itself_on_a_metered_connection`;
- a check by hand fails, the student switches the daily check off, the app asks GitHub once more by itself: `no_check_by_itself_after_the_daily_check_was_switched_off`. PRIVACY promises the opposite.

*Fix:* a quiet retry goes through `choose`; no retry while `daily_check` is off; `set_options` clears `retry_at` when it no longer applies. A download the student asked for may go on, but not onto a metered connection without asking.

**F2. A waiting version is lost from view when a newer one cannot be fetched** (`core.rs`, `refuse`, reached from `download_failed`). Version 0.5.0 is verified and `ready`; the quiet download of 0.6.0 fails; the state becomes `failed`, "Restart to update" does nothing, and installing on quit would not happen either. Test: `a_waiting_version_stays_ready_when_a_newer_one_cannot_be_fetched`. *Fix:* when `stored` exists, a failed quiet download returns to `rest()`.

**F3. One key can be given two roles** (`manifest.rs`, `Keys::new`). Keys are compared as text, and the text includes a free comment line. The same key with another comment passes as a second key, so main and manifest could be joined by a mistake while pasting. Test: `one_key_with_two_comments_has_not_two_roles`. *Fix:* compare the decoded second line. This is a guard against our own mistake, not an attack from outside.

**F4. "Never older than the data" compares with the program, not with the data** (`mod.rs`, `schema: tabula_store::SCHEMA_VERSION`; `core.rs`, `candidate`). §3.6 says "lower than that of its **own database**". Someone who reinstalled an older build has database 5 and program 3; a manifest with 4 is accepted, and the result still cannot write. No data is lost, but the rule is not kept. *Fix:* the higher of the program's version and the database's own number. The updater opens before the store, so the number must be passed in later. (Found by reading, no test.)

### Before the first release

**F5. The 30-second silence limit** (`net.rs`, `read_timeout`). See "Buffered answers" below. As written, every download that takes longer than 30 seconds would fail on a computer whose security software also holds back HTTPS answers.

**F6. Beta testers would get nothing** (`record.rs`, default channel `stable`). Until the first stable release there is no stable manifest: both addresses answer 404. Silent checks fail silently, "Check for updates" says "Update failed", and a beta is found only by those who change the channel. *Fix, simplest:* publish a signed `latest-stable.json` from the first day, naming the first public build. Otherwise the build must carry its default channel.

### Notes

- N1. `is_offline` is `is_connect()`, which very likely covers TLS failures as well (not tested). A refused certificate would then appear as "Waiting for internet" and be tried every five minutes without end. Let the interval grow, and separate certificate errors.
- N2. `slow_is_not_silent` returns early and counts as passed where answers are buffered. It should fail in CI when it cannot test.
- N3. `is_metered` asks Windows while the state is locked; a slow answer holds up `update_status`. Ask before locking.
- N4. `emit` reaches every window. Harmless with one window; use `emit_to("main")` before a tray popover or an AI frame gets the right to listen.
- N5. `fake.rs` is compiled into release builds but cannot be reached there. Add `DEV` to the condition in `open`, so that this does not rest on `Dev::from_env` alone.
- N6. The branch lacks one documentation commit of `feature/shell`. The deletions in the difference between the two come from that, not from the author. Bring it up to date before merging.

## Checked as an attacker

| Question | Result |
|---|---|
| Order of checks | envelope limited to 256 KB → signature by a manifest or spare key that is not retired → `format`, `kind` → channel → two-day limit → highest sequence for this key → newer than the program and the build → withdrawn, size, HTTPS → stage. Only then does the plugin see the text (`restore_update`), and it adds its own signature, signed version and "newer" |
| Roles | the allowed keys are chosen by kind of object first; the plugin gets exactly one program key; old-style signatures are refused |
| Spare outranks | the replaced manifest keys are stored and refused from then on |
| Swapped file | **closed.** The file is read once into memory, verified, and that same memory goes to the installer seam, whose `install` verifies it again. What remains is the plugin's own temporary copy, written just before the start; only a program of the same user could change it |
| Path | the name comes from a verified version of plain numbers, never from the network. The folder lies in the user's own data folder. Links set by the same user are out of scope |
| Plugin commands from the page | **not reachable.** No `updater:` permission exists in the only capability file, a test fixes the exact list, and the plugin is not even registered without keys |
| `core:event:allow-listen` | a script in the main window can listen, not send. It can read the `update-prepare` token and answer it, but such a script could already call every command of that window. No address, path or key passes through events |
| TLS | certificates are checked by the system's own verifier; nothing in code or configuration switches that off. HTTPS is forced, also after redirects (at most five). HTTP to `127.0.0.1` is `cfg(test)`, stricter than the specification asks |
| `ring` provider, marked deprecated | acceptable. The plugin's `check`, which is not used, installs the same one. Building an own TLS configuration would mean more security code of our own. Keep the exact pin and look again at each plugin update |
| Secrets | no key material in the difference; test keys exist only in memory; all four secret scans are clean |

## State machine

The transitions of §5.6 agree with the code, apart from F1 and F2. The numbering of work (`run`) and the "older work only" rule for ending it are sound: no order of locks can block, and late results do not count. **54 runs** of all update tests with 1, 2, 4, 8, 16 and 32 threads: no failure.

## The author's choices

| Choice | Judgement | Into the specification? |
|---|---|---|
| Error `clock` | right; "check the date" needs it | **yes** (§5.6, §6) |
| Test keys in memory only | better than §8: no exception in the secret scan | **yes**, replace the sentence in §8; §7 job 2 still needs a throw-away key for the build |
| `target` set to the plain entry | right: the plugin would prefer an unchecked `…-nsis` entry | **yes** (§3.3) |
| `available` after a restart | right | yes, one line |
| `securityMinimum` stored | right: a restart must not switch online features on again | **yes** (list of kept values) |
| `busy` without an answer | right | yes |
| `verification` or `blocked` at installation | right; the table names only `installer`, `blocked` | yes |
| Change of channel stops the download | right | yes |
| Offline retry after 5 minutes | acceptable for a lost network, with F1 and N1 | **yes**, with a growing interval |
| Stable by default without a manifest | **not right**, F6 | **yes** |
| Notes in the system's language | wrong for a student who chose another language in the app. The interface should pass its language, with the system's as the fallback; `update_status` and `update_notes` need it | **yes** |
| Address of the download page | GitHub's list of releases is fine for now, but it also shows the `updates` release. Use the project's page once it exists | yes |

## Buffered answers

On this computer a slow HTTP answer arrives only when it is complete; the test says so and stops. Whether HTTPS is held back too is not known. If it is, "no data for 30 seconds" really measures the whole download.

**Proposed rule:** no silence limit for the file. Instead one limit for the whole attempt: 2 minutes plus the size at 32 KB per second, so about 23 minutes for 40 MB. Three attempts as now. The size is signed, so the limit cannot be stretched by an attacker. The price: a dead connection is noticed later, which matters little in the background; Close and "Try again" stay available. Keep 15 s and 3 s for the manifest, which is small.

**To measure on a real HTTPS connection:** time to the first byte and between pieces for a 40 MB file from GitHub, with a limited speed, with and without the security software's web scanning, and whether the certificate seen is GitHub's or the scanner's.

## Dependencies

`tauri-plugin-updater` 2.14.1 (pinned exactly), `fs4` 1.1.1 (MIT or Apache-2.0), `minisign-verify` 0.3.2 (MIT), `rustls` 0.23.49, `ring` 0.17.14 (Apache-2.0 and ISC), test only `minisign` 0.11.0 (MIT) and `tempfile`. `cargo deny`: advisories, bans, licences, sources ok; the stricter check for `tabula-core` ok, and `tabula-core` is unchanged. The test server is only a dev-dependency.

**CI must prove:** compiling and testing on `windows-11-arm` (`ring` assembles ARM code there and probably needs clang on the runner) and on `macos-15`; and that `slow_is_not_silent` really tests somewhere.

## Gates run by the reviewer

| Gate | Result |
|---|---|
| `rust`, scope core, store, desktop | passed: format and Clippy clean; **393 tests passed, 0 failed**, 12 ignored (5 of them from this review) |
| `frontend` | passed: lint, type check, 33 tests, build |
| `licences` | passed, no known vulnerabilities |
| `secrets` | passed |

Not checked: ARM64 and macOS builds; a release build (that the test-only parts are missing there follows from reading); the author's fifteen broken protections were not repeated, because code was read-only.

# Re-review, 2026-12-30

Reviewed: the repaired, uncommitted work in the feature/updates worktree over `b3b4d78`. The app was not started, no installer was run, nothing was staged.

## Final verdict: PASS

F1 to F6 are repaired. Two small things remain: R1 before real public keys are put in, and the specification (below).

| Finding | Result |
|---|---|
| F1 offline retry | **Confirmed.** A quiet retry goes through `choose`; a download the student asked for waits on a metered connection; nothing is retried with the daily check off. The wait doubles from 5 minutes to 4 hours |
| F2 waiting version | **Confirmed.** The verified file stays `ready` or `scheduled`; a refused newer file is still held for 7 days |
| F3 one key, two roles | **Confirmed.** The key material alone is compared, without comment and key number. See R1 |
| F4 schema | **Confirmed.** The higher of the program's number and the file's own is used, read anew at each check through a read-only connection. Newer database: the rule holds (tested). Missing, locked or damaged file: the program's number counts. That is the right side to fail on: a repaired version must not be kept away, and an older program opens newer data only for reading |
| F5 time limit | **Confirmed.** 2 minutes plus size at 32 KB/s, 23 minutes for 40 MB, no silence limit. The new test really tests on a computer that holds answers back: one download longer than the fixed part succeeds, one that is too slow ends after three limited attempts |
| F6 empty channel | **Confirmed.** 404 at the first address means "up to date" only while no manifest of the channel was seen, and `lastCheckedAt` stays empty. The limit: whoever can answer 404 to a fresh installation can hide the first update; that is the "standing still" of UPDATES §4.2. A tester on stable is told "up to date" while a beta exists, so a signed stable manifest from the first day remains the better way |
| Language | **Confirmed.** The interface passes it; the system's is used until then |
| Notes | N1, N2, N3, N5 done. TLS failures are told apart from "offline" and tested. N4 waits for a second window, which is right |

**R1 (small).** `manifest.rs`, `Key::new`: `split_off(10)` panics when the second line of a key is too short. A key cut short while pasting would stop the app at its start instead of switching updates off. *Fix:* call `PublicKey::decode` first, or check the length. Test, marked `ignore` until then: `a_key_cut_short_means_no_keys`.

**Specification.** UPDATES.md does not yet contain the choices listed above, nor the new time limit, the retry intervals, the empty channel and the language argument. Step 2 builds on that contract, so add them before it starts.

**`TABULA_UPDATE_FAKE` in a release build.** The library was compiled with the release profile and searched: the name of the switch and its message are not in it, and no other way leads to the fake source. A few inert helper functions and texts of `fake.rs` are still compiled in. Harmless.

## Gates run again

| Gate | Result |
|---|---|
| `rust`, scope core, store, desktop | passed: **404 passed, 0 failed**, 7 ignored (8 with the new test for R1) |
| `frontend` | passed, 33 tests |
| `licences`, `secrets` | passed |
| Repeats of the update tests, 1 to 32 threads | 12 runs, no failure |
| Release profile, library only | compiles |

Still open as before: ARM64 and macOS in CI, and the measurement on real HTTPS before the first release.
