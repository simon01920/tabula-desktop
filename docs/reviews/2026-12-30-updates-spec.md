# Review: automatic updates specification

Date: 2026-12-30. Reviewer: independent gate, documents only. Reviewed: working tree on `feature/shell` over `1064fcb`, uncommitted: [UPDATES.md](../specs/UPDATES.md) (427 lines) and its edits in PLAN, ROADMAP, PROJECT_STATE, SECRETS_MAP, SECURITY, RELEASE_TEST_MATRIX, PRIVACY, plus the last rows of DECISIONS. Nothing was built, started or signed.

## Verdict: PASS WITH CONDITIONS

The core is sound: a mandatory signature bound to the version, no updater permission for the web view, a per-user install, a key the build never sees, an honest "no automatic way back". The facts taken from Tauri are almost all right, also in the **released** versions. Step 1 of §10 (update logic) may start once B1 and B2 are in the text; step 2 (interface) needs B3 first.

## Blocking (correct the specification first)

**B1. A release that dies at start-up can never be repaired by an update (§5.1, §5.5).** The check runs 60 seconds after Today is usable. A version that ends earlier never checks, yet §5.5 says a bad version "is fixed by a higher version". The dialog on the third start offers Try again, Download page and Show my backups, but no update.
*Fix:* add "Look for a repaired version", run from Rust before the web view and the database, using the normal check, verification and installer. Say that no in-app recovery exists when the program file itself cannot start (damaged file, blocked by security software): then only the download page helps. Extend test 13: broken 0.1.1, repaired 0.1.2 offered and installed from the dialog.

**B2. The replay defence is overstated (§4.2, row 3; RELEASE_TEST_MATRIX §8, "Modified manifest otherwise").** The text says that with an old manifest "the student stays on the present version at worst". Not so. Whoever controls the manifest can offer **any** version that we once signed and that is newer than the installed one: a withdrawn build, one with a known hole, or a beta to a student on stable (a beta carries the same signature, §3.4). `requireSignedVersion` does not stop this, and `withdrawn` is itself unsigned. The 30-day notice does not fire either, because a replayed manifest counts as a successful check.
*Fix, minimum:* state this remaining risk in both documents. *Better:* sign the manifest with a separate, online manifest key and give it a rising sequence number, which the app remembers. That key could only choose among builds already signed by the main key. If this is not chosen, record why.

**B3. The contract between Rust and the interface is incomplete (§5.6, §6).** PLAN runs R3 and R3a in parallel, but:
- the interface has Cancel (state 4), Later (5, 9), Not now (3), Download page (7, 10) and What's new (8); none of the five commands does these, and SECURITY §11 fixes the number at "only five";
- `update_status` has no field list, no state names and no error codes. State 7 needs at least: network, signature, disk, security software, installer, busy;
- the change from one state to the next is not defined: what Cancel leads to, how long "Not now" lasts, whether "Ask me first" also installs on quit;
- state 7 shows a toast "only after a check or a start by hand", but §5.5 shows "The update didn't work" after a failed installation on quit, which nobody started by hand;
- DESIGN_SYSTEM §8.16 allows **one** action in a toast; state 7 lists two.

*Fix:* one typed record, one transition table, the missing commands, and SECURITY without the number.

## Should fix

**S1. "On quit" may hardly ever happen (§5.3).** RELEASE_TEST_MATRIX §4 tests "close hides, quit exits", with the tray icon on by default. §5.3 treats this as a possibility ("if closing later only hides"). Most students would then never quit, and the default path would rest on one toast after 7 days. Decide which document is right, and add an occasion for the hidden app (for example: hidden, idle, no lesson running), or tell the owner in UP-4.

**S2. Starting the app during a silent installation (§5.4, U).** The template answers part of this. If the new copy runs before the installer's check, it is **closed by force** (`RmShutdown` with `RmForceShutdown`), and after an update on quit nothing starts again. The new copy would also read "installing" in `state.json`, report a failure and count it towards the two failures. *Fix:* a copy that finds a fresh "installing" mark says "Tabula is being updated", opens no store and ends. Give the mark a time limit.

**S3. No timeouts, no limits, no metered connections.**
- The plugin sets no timeout unless told to; a server that never answers blocks "at most one request at a time" for good, and step 4 of §5.3 would hold up quitting. Set one for the check, a short one (about 3 s) on quit, and a read timeout for the download.
- The manifest is read without a size limit; test 8 ("huge") cannot pass with the plugin's own check unless the client is configured or the manifest is fetched by the app.
- `download` has no way to stop from its progress callback; "stops above 200 MB" and Cancel mean dropping the task. Say so.
- Metered connections are not mentioned at all. An unasked download of 15–40 MB over a phone needs a rule: on a metered connection, wait and show state 3.

**S4. Redirects are forgotten (§3.3, test 16, PRIVACY).** GitHub answers a release file with a redirect to `release-assets.githubusercontent.com` (checked). So "only the two addresses" in test 16 fails as written, and the HTTPS rule covers only the first address. *Fix:* restrict the HTTP client to HTTPS through `configure_client`, name the third host in test 16 and PRIVACY.

**S5. Temporary installers pile up (§5.2).** The plugin writes the installer to its own kept folder in the temporary directory and then calls `exit(0)`, which skips the clean-up. Each Windows update leaves 15–40 MB behind. Delete `…-updater-*` folders of this app at the next healthy start, and count the second copy in the disk-space rule.

**S6. macOS can ask for a password (§1 point 3, §5.3).** §2 says so correctly: if the folder is not writable, macOS asks for an administrator password. §1 promises "without an administrator prompt" for all systems. A student without administrator rights would get that dialog while quitting. *Fix:* test for write access first; if there is none, never install on quit, show state 10.

**S7. The signing job is not specified tightly enough (§7).**
- `tauri signer sign` must come from somewhere. A normal `pnpm install` would run in the job that holds the key and undo the separation. Install only the pinned CLI package with scripts switched off, in a step before the key is present; pass key and password only to the signing step, as environment values, never as `-k` or `-p`.
- No job permissions are listed. Default `contents: read`; `contents: write` only in `publish` and `promote`; `id-token` and `attestations` write only where attestations are made.
- "Started by a tag `v*` on `main`" is not something the trigger enforces: the workflow file comes from the tagged commit. Whoever can push a tag can change job 1. Add a tag rule in the repository and let the approval text show commit, branch and CI result, because the approval is the only real barrier.
- Administrators may bypass environment protection by default. §9 step 2 should switch this off.
- Say plainly that a hostile build dependency can still change the program that is then signed; the split protects the key, not the content.
- Name the tool that verifies the signatures in job 4.

**S8. Windows signing cannot be a job after the build (§7 job 3).** The installer template packs the main program at bundling time and signs the uninstaller there too. Signing the finished `-setup.exe` leaves the installed program unsigned, and Microsoft says Smart App Control checks **all** executable files. Signing must happen inside the bundling (`signCommand`), or build and bundle must be split. On macOS, too, the archive has to be made after signing.

**S9. SignPath (UP-2, RELEASE_TEST_MATRIX choice 5, PLAN).** "Apply now" collides with its published terms:
- the project "must already be released in the form that should be signed"; there is no release yet;
- no proprietary component, "especially code published by a maintainer", and no commercial dual-licensing. The logo is now "all rights reserved" and paid plans are planned: ask before relying on it;
- the publisher shown to students is **SignPath Foundation**, not the owner;
- two-factor sign-in, a "Code signing policy" on the home page and approval of each signing request are required.

Recommend: a first unsigned test release, then the application, with these questions in it. "Free" is right, but acceptance is open; keep the fallback cost visible.

**S10. Immutable releases are rejected for a wrong reason (§3.2).** GitHub's guide says immutability "will only apply to future releases". Create the `updates` release first, then switch it on: version releases become locked, the manifests stay changeable. (Confirm in test 18.) This removes the possibility of exchanging published files with a stolen token.

**S11. How often it checks, and the privacy text.** §1, §6 and PRIVACY say "once a day". §5.1 has a trigger at **every** start, §5.3 checks again on quit, and §3.5 describes "checks every start" as special to security updates. Choose one rule (suggested: at start only if the last success is over 24 hours old) and word the texts to match. PRIVACY also says of both hosts "we receive no list of who checked"; for the reserve address on the project's own domain that is not certain, since its operator is the project.

**S12. The reserve address helps less than claimed (§3.1).** The plugin goes to the second address when the first gives no success status, or JSON of the wrong shape. If it gets a success answer that is not JSON, it stops with an error. If the GitHub name is given up and taken by someone else, the first address **answers**, and the reserve is never asked. Say "never release the account name", or put the own domain first (this changes the privacy text).

**S13. The product name is as final as the identifier (UP-6).** The template derives the installation folder and the uninstall entry from the product name. A rename after the first installer leaves a second copy beside the old one. The project name is a working name, so the owner must confirm **both**. The identifier warning itself is right, but "loses the data folder" should read "the app no longer finds it; the files stay".

**S14. Owner's words.** The owner asked for "the pop ups and everything". §6 decides "never a dialog, a new window, a system notification". The quiet design is well argued and follows the design rules, but it narrows the request and is not among UP-1 to UP-6. Put it to him with the drawings.

**S15. DECISIONS, brand row.** It says "NOTICE states: … © 2026 …, all rights reserved … the same statement lies beside the artwork". At this revision NOTICE has the older trademark paragraph, and no other tracked file carries the new line. Make the change, or write "will state".

## Notes

- N1. WebView2 is not mentioned. In update mode the template skips its installation, which suits the no-prompt rule. But `minimumWebview2Version` would start the Edge updater with `needsadmin=true`: write down that it must not be set.
- N2. Quitting and then shutting the computer down at once is the everyday form of the "power cut" row. Measure the installation time in test 9 and name this case.
- N3. "Restart to update" passes the old command-line arguments on. A start through a link or a notification would be repeated; filter them.
- N4. A platform missing from the manifest gives an **error** (`TargetsNotFound`) when the version is newer, not "no update". The app must translate it.
- N5. The spare key need not cost a second download: the signature names its key, so the app can choose the public key first.
- N6. The insecure-transport switch is a configuration value, not a build option; "compiled in only with `dev-switches`" needs one sentence on how. Debug builds only warn.
- N7. `set_update_options` lets a script that reaches the main window switch updates off. Low risk; consider a confirmation in Rust for "Off".
- N8. With updates "Off" no security notice can ever appear. Say so beside the setting.
- N9. Two quick closes before Today is usable count as failed starts. Count only abnormal ends.
- N10. §9: let the owner prove each backup by signing a dummy file from the **second** stick. Both passwords in one password manager are one point of failure.
- N11. Replacing a release file means delete and upload; for a moment, or after a failed upload, there is no manifest. Harmless (silent retry), but `promote` should check the result.
- N12. A GitHub release holds a limited number of files; irrelevant here.
- N13. Test plan: executable without a real release or key, and it respects the second-screen rule. Tests 9, 11 and 13 start installed **release** builds, where `TABULA_WINDOW_AT` does not exist; run them in CI or a virtual machine, not on a developer's desktop.

## Facts checked

Fetched directly on 2026-12-30: Tauri documentation sources, plugin and CLI source, GitHub, Microsoft, Cloudflare, Supabase and SignPath pages. context7 was not used, because the primary sources were reachable.

**Development-branch concern settled.** Compared with the released tags `updater-v2.14.1` and `tauri-cli-v2.13.1`: `config.rs`, `generate.rs`, `installer.nsi` are identical; `updater.rs` differs only for BSD; `sign.rs`, `bundle.rs`, `updater_signature.rs`, `process.nsh` differ in ways that touch no claim. Claims resting on source alone (3, 4, 11, 13, 18, 20) hold for the released versions.

| # | Claim | Result |
|---|---|---|
| 1 | Current versions 2.14.1 and 2.13.1 | right |
| 2 | Signature cannot be switched off; public key is text | right |
| 3 | HTTPS enforced for the manifest, only a warning for the download | right |
| 4 | Required and optional manifest fields; whole file validated first | right |
| 5 | Next address when one does not succeed | right, with the gap in S12 |
| 6 | Only greater versions; downgrade needs a setting | right |
| 7 | `requireSignedVersion`; CLI writes the version since 2.12.0 | right |
| 8 | Verified after download and before `install` | right |
| 9 | `restore_update` always needs a signed version | right |
| 10 | Download in memory, no resume | right |
| 11 | No delta updates | no such option in documentation or source |
| 12 | Windows: `exit(0)` after starting the installer; error if it does not start | right; the hook runs **before** the start attempt |
| 13 | `restart_after_install(false)` | right |
| 14 | `passive`, `basicUi`, `quiet` and the rights limit | right |
| 15 | macOS swap, fallback, administrator prompt | right |
| 16 | `raw_json` keeps extra fields | right |
| 17 | User agent names plugin and version only | right |
| 18 | Per-user install in `%LOCALAPPDATA%` without administrator rights; ARM64 installer emulated | right |
| 19 | Silent installer closes a running copy by force | right |
| 20 | `bundle.windows.allowDowngrades` defaults to true and covers silent mode | right |
| 21 | `request_restart` delivers the exit events | right |
| 22 | CLI only warns when key and configuration differ | right |
| 23 | `signer generate -w` creates the folder and `.pub`, refuses to overwrite | right; the commands in §9 fit the package script |
| 24 | `signer sign --app-version` | right |
| 25 | Required reviewers and environment secrets on free public repositories | right; administrator bypass not mentioned (S7) |
| 26 | GitHub: under 2 GiB a file, no total or bandwidth limit | right |
| 27 | Immutable releases are for the whole repository | incomplete, conclusion wrong (S10) |
| 28 | Unsigned files start at zero reputation for each version; Smart App Control | right |
| 29 | Cloudflare static files free, Worker 100,000 a day; Supabase 1 GB | right |
| 30 | `--config` merging | right |

Settled here: attestations are free for public repositories on the free plan (GitHub data file for that page), so §11 can drop that point.

Not confirmed: the Apple price (not found in the fetched page; the figure is already in RELEASE_TEST_MATRIX), that the CLI asks for a password twice, everything the specification itself marks U.

## Other checks

- **Keys:** the commands are safe. The private key goes to a file, the password is asked for, nothing lands in shell history, chat or the repository. Rotation with a spare works with what the plugin offers (`pubkey` at run time) but is untested; test 7 covers acceptance, no test covers the release that **replaces** a key. Add one.
- **Forks and pull requests:** cannot reach the environments. **Voices** are kept apart properly. **Forced updates** never lock local data.
- **Consistency:** SECURITY §11, SECRETS_MAP note 2, RECOVERY §2 and §5, READ_ALOUD §5, SYNC_CONTRACT §9, PLAN and ROADMAP agree, apart from the points above. ENTITLEMENTS needs no change.
- **Decided or proposed:** nothing is presented as decided by the owner that he did not decide, apart from S14. UP-4 before the interface and UP-6 before the first installer are the right moments.
- **DECISIONS:** the three new rows have four cells, are public-safe, and quote the owner correctly (one spelling silently corrected). His name stands only in the brand row.
- `bash .work/linkcheck.sh`: clean.

# Re-review, 2026-12-30

Reviewed: the corrected working tree (UPDATES.md, 610 lines, uncommitted) and its companion edits; the drawings in the private concept folder were read as text, not rendered. Nothing was started or built.

## Final verdict: PASS WITH CONDITIONS (R1 to R5)

B1, B2 and B3 are answered in substance, S1 to S14 are handled, **S15 is not**. The new parts bring five new gaps. Each needs a few sentences in the specification, no new design. R1 to R3 must be in the text before step 1 of §10, R4 before step 3, R5 before the DECISIONS row is committed.

## Conditions

**R1. Bind each key to its role (§4.1, §3.3).** "A signature names its key, so the app picks the right public key" allows an implementer to choose among all three. Then a file signed with the **manifest** key would be accepted as a program, and the separation is gone. Write: program files accept only main or spare; manifests accept only manifest or spare. Add to test 7: a program signed with the manifest key is refused.

**R2. A leaked manifest key can block the rescue (§3.3, §4.1).** The highest sequence seen is remembered. A thief signs one manifest with a sequence far in the future; every computer that reads it then refuses all later genuine manifests, also the one signed with the spare. So "less urgent: the thief can offer only genuine builds" is wrong. Write: the highest sequence is kept **per key**, a valid spare-signed manifest outranks the others, and a sequence clearly in the future is refused. Test it.

**R3. Rotation leaves late computers behind (§4.1).** The envelope holds one signature. After a rescue, new releases are signed with new keys, which an old version does not know. A computer that was off during the rescue finds a manifest it cannot verify and stays there, although the table promises "nothing" to notice. Write: the old manifest address stays for good on the spare-signed rescue release, and new builds read a new address (or the envelope carries several signatures). Test 7 should include the late computer.

**R4. Crash detection and tray installation (§5.3, §5.7).**
- *Second click during a slow start.* The mark is written as "the first thing", so before the single-instance check. An impatient second and third click during a long migration read the running copy's mark as abnormal ends; recovery mode could then copy the database or install while the first copy is migrating. The second copy's orderly end would also clear the first one's mark. Write the mark only after this copy holds the single-instance lock, and let recovery mode hold it too.
- *Hidden start.* After a tray installation the app returns hidden. Say what "Today is usable" means then; otherwise each shutdown before the window is opened counts as an abnormal end.
- *Failed silent installation from the tray.* The installer starts the app again only on success. After a failure Tabula stays closed, without tray icon, and reminders end where the last ones were handed to the system. State this, and either relaunch the old version or list it as a known limit with the number of days planned ahead. Add it to tests 9 and 11.

**R5. S15 is still open.** DECISIONS says "NOTICE states: … © 2026 …, all rights reserved … the same statement lies beside the artwork". NOTICE is unchanged and has the older trademark paragraph; no such statement was found in README, PROVENANCE or the icon folder. UPDATES §4.3 now cites NOTICE for it as well. Change NOTICE, or write "will state".

## Answers

- **B1, buildable: yes on the evidence read.** `rfd` shows system dialogs without a web view and is already used that way in the app; three own button texts need `common-controls-v6` on Windows, as the text says. The updater needs only a Tauri app with the plugin's state, not a window, and the main window has `create: false`. A missing web view runtime is honestly marked unverified (§5.7, §11). In the last column of test 13 it reads as a pass criterion, which is correct for a test. The detector's idea is sound: the mark is cleared once Today is usable, so a forced shutdown later in the day does not count, and two in a row during the start lead only to a dialog with "Start anyway". R4 closes the rest.
- **B2, order of checks:** right: signature, channel, sequence, then the rest; then the plugin checks the file, its signed version and "newer". The two do not bypass each other: `restore_update` always demands the signed version and applies the version comparison, `install` verifies again, and the web view cannot reach the plugin. Withdrawn builds and betas can no longer be pushed to a computer that has seen a newer manifest. After loss of `state.json` or a fresh installation the build time is the floor; the text says what that leaves open.
- **"What remains unprotected"** is honest and covers withheld news, the unseen old manifest, account takeover and the hostile dependency. The program file that does not run is stated in §5.7. Missing is R2.
- **B3:** the types, commands, errors and transitions are enough to start both sides, and match the drawn states. Small gaps: "Update now" on a security banner downloads first and then installs, but no transition or field expresses "install when downloaded"; the end of the 3-day hiding is not in the table; the progress window at the next start is missing from the exceptions to "never a window that opens by itself".
- **Automatic installation from the tray:** the conditions are careful, `/S` shows no window, no administrator prompt is possible per user, and the toast "Updated to …" is kept until the student next sees the app. The drawings still promise "Tabula never restarts by itself". The specification says this must change, but its own Settings text still says only "installs when you quit". Correct both before the owner is asked, or he approves something else than what is built.
- **Owner decisions UP-1 to UP-7:** all are open choices with a recommendation; none is presented as decided. The pop-up question is now put to him. Costs are right; the Apple price stays unconfirmed and is listed so.
- `bash .work/linkcheck.sh`: clean.

# Re-review 2, 2026-12-30

Reviewed: UPDATES.md (657 lines, uncommitted), SECRETS_MAP, DECISIONS row 87, the text of the corrected drawings. Nothing was started or built.

## Final verdict: PASS WITH CONDITIONS (three text corrections)

Building step 1 of §10 may start now. The lead can check C1 to C3 against the text; no further review of this specification is needed.

| Item | Result |
|---|---|
| R1 roles | **Confirmed.** The kind of object decides the allowed keys first; only the spare signs both; the manifest names its `kind`; test 7 has both crossed cases |
| R2 sequence | **Confirmed.** Per channel and key, two-day limit, too-new values are not remembered, the spare outranks. The list of what a thief can still do (§4.2, point 5) is honest and complete |
| R3 rotation | **Confirmed, with C1.** A computer that was off for a year gets back: the frozen manifest is signed by a key it knows, is newer than its build, and leads to a build that reads the new address |
| R4 lock, hidden start | **Confirmed.** Lock before mark; "healthy" is defined for hidden starts and for the first opening after them; test 13 covers the clicks and the shutdown |
| R4 guard | **Confirmed as a design, with C2.** Marked untested, and a blocked guard means no tray installation |
| R5 brand row | **Confirmed.** DECISIONS now says "will state". UPDATES §4.3 still cites NOTICE in the present tense; true after the logo commit |
| §9 | **Confirmed.** All seven are open choices; the Apple price is marked as unconfirmed. UP-7 still says the drawings are being corrected |
| Interface and drawings | **Refuted, see C3** |

## Conditions

**C1. The hand-over manifest must reach everybody (§4.1), before step 4.** Say that its `rollout` is 100. With a stage below that, frozen for good, the other computers would never cross. Say also that it may be replaced by one later hand-over release if the first proves faulty; "not changed again" forbids the repair.

**C2. The "installing" mark must not stop the updated app itself (§5.4), before step 3.** Any copy that finds a mark younger than 3 minutes "opens no store … and ends at once". The installer starts the new version within seconds, so read literally every "Restart to update" would end with a closed app. Limit the rule to a copy whose version is not the mark's `to`. Also: before the guard starts the old program, it must check that the installer is no longer running; a slow installer would close that program by force.

**C3. §6 does not carry the corrected copy, before step 2.** The drawings now say "Installs when you quit Tabula, or later while its window is closed." and "Updated to 1.4.0 while the window was closed". §6 has the old popover text, another "new wording" ("rests in the background"), and no second toast. The toast needs the occasion in `UpdateStatus`; `updatedFrom` alone cannot tell the two apart. The drawings also show "Install updates automatically" off and unavailable, with the reason, while "Look for updates once a day" is off; §5.6 does not define that dependency.

## Is the guard the right design?

Yes, for now. The plugin ends the app right after starting the installer, so something outside must notice a failure. A copy of the app needs no new program and has the same file hash as the installed one. A one-time scheduled task would avoid the copy, but security software watches those as well. One simpler thing is worth trying in step 3: the installer template defines no `.onInstFailed`, so an installer hook could start the old program there. Not verified: whether it runs in silent mode. It cannot cover an installer that is killed, so it could only support the guard, not replace it.

`bash .work/linkcheck.sh`: clean.
