# Automatic updates

Status: specification, 2026-12-30, corrected after the [review](../reviews/2026-12-30-updates-spec.md) (pass with conditions). **Step 1 of section 10 is built and reviewed** (contract and update logic in Rust); everything else is not. Pulled forward from M4 by the owner ([../DECISIONS.md](../DECISIONS.md)). The interface (section 6) is **drawn and approved by the owner** (2026-12-30). Related: [SECURITY.md](SECURITY.md) §11, [RECOVERY_AND_MIGRATION.md](RECOVERY_AND_MIGRATION.md) §2 and §5, [RELEASE_TEST_MATRIX.md](RELEASE_TEST_MATRIX.md) §8, [PRIVACY.md](PRIVACY.md), [READ_ALOUD.md](READ_ALOUD.md), [../PERFORMANCE.md](../PERFORMANCE.md), [../DESIGN_SYSTEM.md](../DESIGN_SYSTEM.md), [../SECRETS_MAP.md](../SECRETS_MAP.md).

**V [n]** = VERIFIED: read at source n on 2026-12-30 (list at the end). **P** = PROPOSED: our design. **U** = UNVERIFIED: must be tried before we rely on it. In a table the mark is in the last column or at the end of the cell. **"V, built in step 1"** = confirmed by the code of step 1 and its security review.

## 1. The design in short (P)

1. Signed installers live on **GitHub Releases**. One small **signed** manifest per channel tells the app what is current.
2. After start-up, at most once in 24 hours, the app reads the manifest, downloads a newer version in the background, checks it and keeps it on disk.
3. It installs **when nobody is using Tabula**: on quit, or while the app rests in the tray; or at once on **Restart to update**. On Windows without an administrator prompt.
4. The interface shows one quiet line in the sidebar foot. No window ever opens by itself.
5. A release needs the owner's approval in GitHub. Only that step can reach the signing key.
6. A version that crashes at start can still be repaired: Rust looks for an update **before** the web view and the database open.

Updates are free on every plan and need no account.

**Two routes, kept apart.** This document covers the **program**: app, database migrations, speech engines. **Voices** are data files, downloaded only when the student asks and checked against hashes compiled into the app ([READ_ALOUD.md](READ_ALOUD.md) §5). A voice pack never brings program code, an app update never downloads a voice, and the two never share a manifest or a key.

## 2. What the Tauri updater does

`tauri-plugin-updater` 2.14.1, `tauri` and `tauri-cli` 2.13.1 are current (V [1]).

| Fact | Mark |
|---|---|
| A signature is required and cannot be switched off. The public key is text in the configuration, not a path | V [2] |
| HTTPS is enforced for the manifest address in production. For the **download** address the plugin only logs a warning | V [2][3] |
| A static manifest needs `version`, `platforms.<os-arch>.url` and `.signature`; `notes` and `pub_date` are optional. All platform entries are validated before the version is looked at. The signature is the content of the `.sig` file | V [2] |
| Several addresses may be listed. The next is tried when one gives no success status, but a success answer that is not JSON stops the check. No size limit, no time limit unless set | V [2][3] |
| It offers only a version greater than the running one. Downgrades need an explicit setting | V [2][4] |
| The manifest itself is **not** signed. With `requireSignedVersion: true` the version inside the signature must equal the announced one, so an old build cannot be passed off as a new one. The CLI writes that version since 2.12.0 | V [4][5] |
| `check`, `download` and `install` are separate. The signature is checked after the download **and** again before the installation | V [3] |
| `restore_update` and `verify` allow a download kept on disk to be installed after a restart of the app; a signed version is then always required. So the app may fetch the manifest itself and hand it over | V [3] |
| The download is held **in memory**; there is no resume | V [3] |
| **Delta updates do not exist** in the plugin: every update is the whole installer | V [2][3], read from the documentation and source; no such option found |
| Windows: installing starts the installer and then **ends the app at once** (`exit(0)`). The hook runs before the attempt to start it. `restart_after_install(false)` installs without starting the app again. The installer copy stays in the temporary folder | V [2][3] |
| Windows modes: `passive` (small progress window, the default), `basicUi`, `quiet` (nothing shown, cannot ask for administrator rights, so only for per-user installs) | V [2] |
| macOS: the app is swapped in one step where the file system allows it; otherwise the old one is put back on failure. The app must restart itself afterwards. If the folder is not writable, macOS asks for an administrator password | V [3][6] |
| A platform missing from a newer manifest is an **error**, not "no update" | V [3] |
| `basicUi` adds no option of its own to the Windows installer; the app can add options for each installation | V [3][4] |
| The request names only the plugin and its version (`tauri-plugin-updater/2.14.1`) | V [3] |

## 3. Delivery

### 3.1 Hosting

| | GitHub Releases, files and manifest | Endpoint on Cloudflare | Supabase Storage |
|---|---|---|---|
| Cost | free; no limit on total size or bandwidth, each file under 2 GiB (V [7]) | static files free and unlimited; a Worker 100,000 requests a day free (V [8]) | 1 GB free (V [9]); the owner's plan costs money after the trial |
| Extra secrets | none: the workflow's own token | a deploy token | a service key |
| Who sees the student's IP | GitHub | Cloudflare, and GitHub for the file | Supabase |
| Staged roll-out | in the app (3.4) | on the server | in the app |
| Weak point | the address contains the GitHub account name | one more thing to run | mixes program delivery with student data |

**Recommended (P): GitHub Releases for everything**, plus a **reserved second address** on the project's own domain (`tabula.simondev.app/updates/…`). Nothing has to exist there today. The app asks it whenever the first address gives no manifest with a **valid signature**, for whatever reason, so also if a stranger one day owned the GitHub name. Even so: never give up the account or repository name.

GitHub answers a file request with a redirect to `release-assets.githubusercontent.com` (V, review). That host therefore belongs to the picture in tests and PRIVACY.

### 3.2 Files (P)

```text
release v0.5.0                          one per version
  Tabula.Desktop_0.5.0_x64-setup.exe    Windows x64, also the first-time installer
  Tabula.Desktop_0.5.0_arm64-setup.exe  Windows ARM64
  Tabula.Desktop_0.5.0_aarch64.dmg      macOS, first-time installation only
  Tabula.Desktop_0.5.0_aarch64.app.tar.gz   macOS, for the updater
  *.sig  SHA256SUMS  sbom.cdx.json
release "updates"                       fixed tag, marked as pre-release, never "latest"
  latest-stable.json  latest-beta.json      stay for good; after a key change also
  latest-stable-2.json  latest-beta-2.json  for newer apps (4.1, "generations")
```

On Windows the updater reuses the normal installer; on macOS it uses the `.app.tar.gz` (V [2]).

**Immutable releases: yes** (P). GitHub can lock the files and the tag of a published release; it is a setting for the whole repository (V [10]) and applies only to releases made afterwards (V, review). So: create the `updates` release **first**, then switch it on. Version releases are then locked, and a stolen token cannot exchange their files; the manifests stay changeable. Test 18 confirms the order. A mistake in a version gets a new number.

### 3.3 Manifest (P)

The published file is an envelope: the exact manifest text and its signature.

```json
{ "format": 1, "manifest": "{\"version\":\"0.5.0\", …}", "signature": "…" }
```

The text inside, unfolded:

```json
{
  "version": "0.5.0",
  "pub_date": "2027-02-01T09:00:00Z",
  "platforms": {
    "windows-x86_64":  { "url": "https://github.com/simon01920/tabula-desktop/releases/download/v0.5.0/…x64-setup.exe",   "signature": "…" },
    "windows-aarch64": { "url": "…", "signature": "…" },
    "darwin-aarch64":  { "url": "…", "signature": "…" }
  },
  "tabula": {
    "kind": "tabula.update-manifest",
    "channel": "stable",
    "sequence": 1801472400,
    "bytes": { "windows-x86_64": 24117248, "windows-aarch64": 23068672, "darwin-aarch64": 25165824 },
    "notes": { "en": ["Search is faster", "Week view fixes"], "sk": ["…"] },
    "rollout": 25,
    "withdrawn": ["0.4.8"],
    "securityMinimum": "0.4.2",
    "databaseSchema": 3,
    "manualOnly": false
  }
}
```

- The inner text is the plugin's own format (V [2]) plus `tabula`. **The app fetches it itself**, with a size limit of 256 KB, checks the signature with `minisign-verify` (the library the plugin uses, V [3]) and passes the text to `restore_update`. The plugin's own `check` is not used. The app installs the TLS provider (`ring`) itself, because only the plugin's unused `check` does. The target is set to the plain entry (`windows-x86_64`); by itself the plugin tries `…-nsis` first (V, built in step 1).
- Checks, in this order: signed by a key that may sign manifests (4.1) → `kind` → `channel` is the chosen one → `sequence` → the rest. `sequence` is the time of signing in seconds, so it rises by itself; the workflow refuses to publish one that is not higher.
- **Rules for `sequence`:** the highest one seen is kept **per channel and per key**; a lower one is refused. One more than **2 days ahead** of the computer's clock is refused and **not remembered**, so nobody can block the future with a huge number. If a computer's clock is far behind, every manifest looks too new: Settings then says "Check the date of this computer".
- **A manifest signed with the spare key outranks all others.** Once a computer has seen a valid one, it no longer accepts the manifest key of that generation (4.1).
- A platform that failed to build is left out. The app treats that as "nothing new" and does not pass it on, since the plugin would report an error.
- Every address must be HTTPS, also after a redirect: the HTTP client is restricted to HTTPS (`https_only`, V [22]).

### 3.4 Channels, stages, stopping a release (P)

| Topic | Rule |
|---|---|
| Channels | **stable** (default) and **beta**, chosen in Settings → Updates. A signed `latest-stable.json` exists from the first day. Until one is reachable the app says "You are up to date", without an error or a check time: this applies only when the first address answers 404 and no manifest of that channel was ever seen; later a 404 is `server` (V, built in step 1) |
| Version numbers | plain numbers without "-beta". The channel is a property of the manifest, not of the build. So a beta becomes stable by **copying its entry**: students get the very files the testers used, with the same signatures |
| Leaving beta | nothing is downgraded. The app stays on its version until stable is newer |
| Staged roll-out | the app draws a random number 1–100 once and keeps it on the computer; it is never sent. It takes the update when the number is within `rollout`. Suggested: 10, a day later 50, then 100. A security fix starts at 100. "Check for updates" and the recovery check (5.7) ignore the stage |
| Stop a bad release | put the previous entry back **and** list the bad version in `withdrawn`. Computers that have downloaded but not installed it look at the manifest once more before installing, and delete it. One new manifest, approved and signed; no build |
| Already installed | cannot be called back. The fix is a **new, higher version** |

### 3.5 Security fixes and old versions (P)

`securityMinimum` means "versions below this have a hole". The app then shows the banner of section 6, and skips the roll-out stage.

**Writing and reading always work.** Only online features (sync, AI, billing) are switched off until the update, by the app itself and by the server's `client_too_old` ([SYNC_CONTRACT.md](SYNC_CONTRACT.md) §9). Updating stays possible. A computer that is offline learns of it at the next check.

### 3.6 Database version (P)

- `databaseSchema` is the schema version the build writes. The app **does not take** an update whose number is lower than that of its own database or the version this build writes, whichever is higher; read from the file at each check (V, built in step 1).
- With "only newer versions" this can happen only through a release mistake. The workflow therefore also refuses a build whose number is lower than in any earlier release of either channel.
- Order of events: backup before the installation → new app starts → verified backup and migration in one transaction ([RECOVERY_AND_MIGRATION.md](RECOVERY_AND_MIGRATION.md) §5). If the migration fails, the database is as before and the new app says so.
- Someone who reinstalls an older version by hand gets the read-only view.

### 3.7 Size

The program is 13.2 MB today ([../PERFORMANCE.md](../PERFORMANCE.md)); both speech engines are expected to add 10–25 MB compressed ([READ_ALOUD.md](READ_ALOUD.md) §5.3). Expect **15–40 MB per update** (ESTIMATE). Voices (over 200 MB for Slovak) stay outside and are not touched by an update. Because the download is held in memory once, it is written to disk and freed at once; measure the peak.

## 4. Trust

### 4.1 Keys

| Topic | Rule | Mark |
|---|---|---|
| Kind | key pairs made by the Tauri CLI, protected by a password. Losing the key **or** the password ends updates for installed apps | V [2][11] |
| **Three pairs** | *Main* key: signs program files. *Manifest* key: signs only manifests, so it can choose among files the main key has signed, but not create one. *Spare* key: may replace either; its private half is **never** put on GitHub. All public halves are compiled into the app, compared by key material, not text; the same key in two roles means no keys at all (V, built in step 1). The plugin accepts a public key at run time (V [2]) | P |
| **Each key has one role** | **Program files: only main, or spare. Manifests: only manifest, or spare.** The app chooses the allowed keys by the kind of object first, and only then looks at which of them signed. A program signed with the manifest key is refused, and the reverse. The signed content names its kind as well: `kind` in the manifest; for a program the signed version, and the file must be an installer of this system. So the spare key, the only one with two roles, cannot be tricked either | P |
| Who makes them | the owner, on his own computer, with the commands in section 9. Never in chat, never in the repository, never by an agent | P |
| Backup | all private files on two USB sticks kept in different places; the passwords in the password manager, not beside the files | P |
| In CI | main and manifest key as secrets of the environment `release`; the manifest key also in `stable`. A job cannot read environment secrets until a reviewer approves it; required reviewers are available for public repositories (V [12]) | P |

| Case | What to do | What students see |
|---|---|---|
| Planned change | hand-over release (below), signed with the **old** key | nothing |
| Main or manifest key **lost** | hand-over release and its manifest signed with the **spare** | nothing |
| Main key **leaked** | at once: remove the secret, check releases and account sessions, hand-over release signed with the spare; it no longer accepts the leaked key; `securityMinimum` raised | the security banner. A thief also needs the manifest key and a place the app reads |
| Manifest key **leaked** | the same way and just as fast: spare-signed manifest first, it outranks the thief's at once; then the hand-over release | the next update |
| Main **and** spare lost, manifest key still there | `manualOnly: true`: the app says it cannot update itself and opens the download page, whose address is **compiled in**: GitHub's `/releases` now, the project's page later (V, built in step 1) | one manual reinstall; the data stays |
| All lost | nothing can be announced in the app; only the website and GitHub | the same, if they hear of it |

**Changing a key: generations (P).** Nobody may be left behind, also not a computer that was off for a year.

1. The **hand-over release** knows the old and the new keys and a new spare. It is signed with a key the old apps know: the old one, or the spare.
2. It reads the **next pair of addresses** (`…-2.json`). All later releases and manifests are signed with the new keys and published only there.
3. The old addresses **stay for good** and point to the hand-over release for ever. That manifest is signed with the old or the spare key and has **`rollout` 100**: with a lower stage, left like that for good, the other computers would never cross. It stays **replaceable**, but only by a later hand-over release, signed with a key the old apps know, if the first one proves faulty.
4. The hand-over release accepts the old key (if it was not leaked) and the new one; the release after it accepts only the new one. There is no date on which something expires.

| Computer | What happens |
|---|---|
| On during the change | hand-over, then the next release, unnoticed |
| Off for a year | finds the hand-over release at the old address, installs it, checks **at once** at the new address, and installs the present version on the next occasion. Several changes missed: the same, step by step |
| Off, and the thief of a leaked manifest key still controls the old address | see 4.2, point 5 |
| Anything else that cannot be verified | no news for 30 days: Settings says so and links to the download page. The project's page shows the version, its SHA-256 and how to compare it, and the attestation (section 7). Installing by hand over the old copy keeps all data; the recovery dialog (5.7) leads to the same page |

### 4.2 Attacks

**The real guarantee.** Installed is only a file that the main (or spare) key signed for exactly the announced version, and that is newer than the running one. **That alone is not enough:** every version we ever signed stays validly signed, also a withdrawn one, one with a known hole, or a beta. Whoever could write the manifest could offer any of them. Therefore the manifest is signed too and carries channel and sequence.

| Attack | Defence | Mark |
|---|---|---|
| Altered installer | signature | V [2] |
| Old build announced under a new number | `requireSignedVersion: true`; only newer versions; `allowDowngrades` stays false, and `bundle.windows.allowDowngrades: false` so that the Windows installer refuses too (its default is true) | V [4][13] |
| Host or token stolen: withdrawn build, build with a hole, or beta offered to stable | refused without the manifest key; an old manifest is refused by its sequence, one of the other channel by its channel | P |
| Files of a release exchanged | signature; immutable releases | V [2][10] |
| Script in a note tries to update | the web view gets **no** updater permission, only the app commands of 5.6, and none takes an address, path, version or key. Switching automatic updates off by script is possible but visible in Settings | P |
| Hostile release notes | plain text, at most 10 lines of 200 characters, no links, no HTML | P |
| Download on disk swapped | verified again immediately before installing | V [3] |

**What remains unprotected**

1. **Standing still.** Whoever controls both addresses, or the student's network, can withhold news. The app then stays on its version. Settings shows the date of the newest manifest seen, and says so after 30 days without a verified one. A manifest that is re-sent unchanged cannot be told from "no release this month".
2. **An old manifest on a computer that has not seen a newer one**, for example after a fresh installation of an old file. Manifests from before the build time of the app are ignored, but a later one can still lead to a version that was withdrawn afterwards. The first current manifest corrects it.
3. **The owner's GitHub account.** Whoever takes it over with its second factor can approve a release and use the keys kept there. Remedy: a passkey, and administrator bypass off (section 9). Stronger: keep the main key off GitHub and sign each release on the owner's computer (UP-1, alternative).
4. **A hostile build dependency** changes the program before it is signed. The signature proves origin, not innocence.
5. **A leaked manifest key together with a place to publish.** Until a computer has seen the spare-signed manifest, the thief can: offer it any **genuine** build newer than its own, also a withdrawn one, one with a known hole or a beta; hide real updates, by always being up to 2 days ahead; show a false security banner or "update by hand", which switches online features off. He cannot install a program that is not ours, cannot reach data, and cannot block the rescue for a computer that receives it.
6. **Main and manifest key stolen together** with a place to publish: foreign programs, until the spare replaces both. This is the worst case, and the reason for UP-1's alternative.

Considered, not chosen: separate program keys for beta and stable. The plugin would allow it (the key is set at run time and the signature is not inside the file), but the signed channel gives the same protection with one key less to keep safe. A separate revocation list from a second origin: the signed `withdrawn` list with its sequence does the same.

**No certificate pinning (P).** HTTPS with the system's trust is enough because the file is signed. A pinned certificate that changes would strand every installed app.

### 4.3 Signing for the operating system

This is a second, separate signature. **The updater works without it.** It always comes **before** the updater signature, because it changes the file.

| | Without it | With it |
|---|---|---|
| Windows, first download | "Windows protected your PC"; the student must choose "Run anyway". Reputation starts at zero for **every** new version (V [14]) | the warning shows the publisher's name and fades as reputation builds; it carries over between versions (V [14]) |
| Windows, updates | the app writes the file itself, so there should be no browser warning (U). **Smart App Control, where switched on, can block unsigned files wherever they come from**, and one app cannot be allowed alone (V [14][15]) | far fewer problems |
| macOS, first start | only ad-hoc signed: the student must allow the app in Privacy & Security (V [16]) | opens normally after notarisation |
| macOS, updates | replaced by the app itself, so no new prompt is expected (U). Keychain and notification permissions may be asked again, because the identity changes (U) | stable identity |
| Cost | none | Apple US$99 a year; Windows up to about US$300 a year ([RELEASE_TEST_MATRIX.md](RELEASE_TEST_MATRIX.md) §8) |

**SignPath Foundation (free) has conditions** (V [23]): the project must **already be released** in the form to be signed; an open licence without commercial dual licensing; **no proprietary component**, including the maintainer's own; two-factor sign-in; a "Code signing policy" on the home page; approval of every release. The publisher shown to students is **SignPath Foundation**, not the owner. Two points could stop an application and must be asked there: the name, logo and icon are the owner's, all rights reserved ([../DECISIONS.md](../DECISIONS.md); [NOTICE](../../NOTICE) will say so from the logo change on), and paid plans with closed server parts are planned. So: first an unsigned test release, then the owner decides.

### 4.4 Antivirus

On 2026-12-30 an antivirus program deleted builds on a development computer. An unsigned program that downloads and starts an installer looks like what such tools search for. So (P):

- no packer, no renamed or hidden files; the installer is Tauri's standard one;
- the app notices when a verified file has vanished or may not be started, and says "Your security software stopped the update", with the download page, instead of trying again and again;
- after each release the three files are checked with the common scanners, and a false alarm is reported to its maker before the stage goes above 10;
- Windows signing is the real remedy. This is the strongest argument for it.

## 5. In the app

### 5.1 When it checks (P)

| Trigger | Rule |
|---|---|
| Start | not before Today is drawn and usable, then 60 seconds later, and **only if the last success is over 24 hours old**. It adds **nothing** to the start-up time; the measuring script of PERFORMANCE runs with it on |
| While running | 24 hours after the last success, plus a random delay of up to 1 hour. After sleep once, not for every missed day |
| Before installing | once more, only when an update is waiting |
| By hand, or from the recovery dialog (5.7) | at once |
| Failed | silent. Again after 1 hour, then 4, then daily |
| Never | in a development or test build, in a build without public keys, or with "Look for updates once a day" off (then only by hand) |

**Time limits:** connect 10 s; manifest 15 s in all, on quitting 3 s; download: each attempt 2 minutes plus the size at 32 KB/s, no silence limit (V, built in step 1); measure on real HTTPS with and without antivirus web scanning. The plugin sets none itself (V [2][3]); the HTTP client offers all of them (V [22]). A limit that is reached is an ordinary failure and frees the way for the next request.

### 5.2 Download and storage (P)

1. The app applies: signature, channel, sequence, newer, not withdrawn, stage, database version, HTTPS.
2. With automatic updates on, the download starts by itself. **On a metered connection it waits** and shows "Update available" instead; a click downloads anyway. Windows reports this as `Fixed`, `Variable`, roaming or restricted background use (V [24]); macOS has a similar flag (U). "Unknown" counts as not metered.
3. Before it starts: free space for three times the size (memory file, installer copy, new program) plus 200 MB. It is dropped above 200 MB or above the size in the manifest. The plugin has no cancel, so stopping means dropping the running task.
4. After verification the file goes to `updates/` in the app's local data folder, first under a temporary name. The bytes are released from memory.
5. An interrupted download starts again from zero, because the plugin cannot resume.
6. Only one version is kept. At the next healthy start the folder is emptied, and so are this app's own `…-updater-…` folders in the temporary folder, which the plugin leaves behind.

### 5.3 Installing (P)

**Occasions**

| Occasion | When | What the student sees | Installer options |
|---|---|---|---|
| **Restart to update** | asked for | the app closes and opens again where it was | silent, start again |
| **Quit** | through the menu, the tray, or the window where closing quits | the app closes as usual | silent, do not start |
| **Resting in the tray** | conditions below | nothing | silent, start again hidden |
| **Next start** | the update has waited 3 days or longer, and the start was not caused by a reminder or a link | a small progress window for a few seconds, then the app | progress window, start again |

Closing the window only hides the app once the tray icon is on ([RELEASE_TEST_MATRIX.md](RELEASE_TEST_MATRIX.md) §4), so many students will never quit. That is why the third occasion exists.

**Resting in the tray: all must hold.** The window has been hidden for at least 30 minutes and no other window of the app is open; no lesson is running or begins within 15 minutes; no reminder is due within 10 minutes; no save, sync, import, export, backup, download or reading aloud; no unsaved form or unsent note batch; the database is healthy; at most one attempt a day. If the student opens the window during steps 1 to 6, the attempt ends and nothing has happened.

Reminders already handed to the system appear also in the few seconds without the app. After the restart the app plans them again as on every start. It comes back **hidden**: the mark of step 8 tells it so.

**Never** when the computer shuts down or the user signs out: the installer could be killed half-way.

| Step | Detail |
|---|---|
| 1 Ask what is open | event `update-prepare`. The interface closes the editor's batch, waits for every acknowledgement ([ADR-0003](../adr/0003-editor-persistence-and-authority.md)) and answers. An open form with input: on Restart or Quit the usual "Discard changes?"; in the tray: stop. Until it is answered the event is sent again every half second, with the same token: a page that is still loading has not heard the first one, and one that has heard it takes no notice. No answer within 10 s counts as "not ready", error `busy` (V, built in step 1). Closing the window again while the student is being asked asks anew, with a new token: the page with the question may have been loaded again. So a page that had asked and then **freezes** cannot hold the app: closing again ends it after the 10 s, and the unsaved form it had asked about is lost. A page that still answers is never given up |
| 2 A note batch cannot be saved | **no update.** The text stays on the screen |
| 3 Come to rest | no new writes; wait up to 10 s for a running save, sync round, import, export or backup. If it does not end: stop, error `busy`, the update keeps waiting |
| 4 Look once more | manifest with the 3 s limit; offline is no obstacle, except for a version from a channel the student has left (V, built in step 1). Withdrawn → delete and stop. Verify the file again |
| 5 Back up | the verified backup "before update to X" of RECOVERY §2. If it fails: no update |
| 6 Remember the place | window position and size, whether it was maximised, and the open page. The scroll position is not restored |
| 7 Close | tray and reminders finish as on a normal quit, then the store closes. **On Windows the app does this itself before calling the installer**, because the plugin ends the process at once and the normal exit events do not run (V [3]) |
| 8 Mark and install | write the mark "installing" (from, to, time, occasion). On Windows, for Restart and tray: start the guard (below) and wait until it answers. Start the installer. If Windows refuses, the call returns with an error (V [3]): open the store again, error `installer` |
| 9 macOS | swap the bundle, then `request_restart`, not `restart`: only the first is sure to deliver the exit events (V [17]) |

**The page while Tabula closes** (V, built in step 3). Input stops first: the field is left, which ends a composition, and the page and every open dialog are `inert`. Then registered editors are waited for, at most until one second before the deadline. Only then the page asks what is unsaved and answers `ready`. If the installation does not take place, the page and the focus come back. An editor joins with `register` in `updates/drafts.ts`. Contract for the notes editor: When the preparation begins, and before `drafts()` is asked, the editor ends a running composition, closes its batch and waits for Rust to acknowledge every batch; until then, or if one fails, it reports itself in `drafts()`, so that `ready` is never sent. From the moment `updates.isLeaving` becomes true until it is false again the editor is not editable and accepts no change from any source (keys, input method, paste, drop, timers, remote changes), and afterwards it is editable again with the same selection.

**The guard: Tabula must come back (P, Windows).** The installer starts the app again only when it succeeds (V [18]). After a failure Tabula would stay closed, and reminders would end with the last ones handed to the system. So before the installer starts, the app copies its own program file to `updates/` and runs it as a guard. The installer does not touch that copy, because it closes only the program in the installation folder (V [18]).

1. The guard waits until a running Tabula holds the instance lock (5.7). Then it ends. Its file is deleted at the next healthy start.
2. Nobody holds it after 3 minutes, **and the installer is no longer running** (a slow one would close the program by force; the guard waits for its end, at most 10 minutes): it starts the installed program itself, which is normally the old version, hidden if the occasion was the tray. The mark then leads to error `installer`.
3. That program does not start either: a system dialog, "Tabula could not be updated. Please install it again.", whose button opens the download page. A dialog and not a notice, because nothing of Tabula runs any more and a notice could be missed.

If the guard cannot be started, for example because security software stops it, a tray installation **does not take place**, and "Restart to update" says `blocked`. After a failure the tray tries again the next day; after two failures of one version it stops (state `manual`). On macOS no guard is needed for the swap: the app runs until it has succeeded, and goes on running if it fails.

**macOS and the password.** If the app's folder is not writable, macOS asks for an administrator password (V [3]). So the app tests write access **before the download**. Without it, it never installs by itself: state `manual`, "Move Tabula to your own Applications folder, or update by hand". No password dialog can appear unasked.

**What survives.** All data, the open page and the undo steps for planner changes, which are in the database. **Undo inside a note ends**, as on every restart; its history remains.

### 5.4 Windows installation type

| Topic | Rule | Mark |
|---|---|---|
| Per user | `installMode: currentUser`, the default: installed under `%LOCALAPPDATA%`, **no administrator rights and no dimmed screen** | V [15a] |
| Whole computer | needs administrator rights on installation and every update. **Not offered** in v1 | V [15a], rule P |
| Silent or with progress | the updater mode is set to `basicUi`, which adds nothing by itself (V [3]). The app adds `/S` (silent) or `/P` (progress window), and `/R` to start again. `restart_after_install(false)` always, so old command-line arguments are **not** passed on | P, test 9 |
| Program still running | the silent installer closes a running copy **by force** (V [18]). Step 7 makes sure nothing is left to lose | V, rule P |
| App started during the installation | a copy that finds a mark "installing" younger than 3 minutes **and whose own version is not the mark's `to`** opens no store, sends the system notice "Tabula is being updated. Open it again in a moment." and ends at once. It counts as no failure. **The updated version itself (own version = `to`) is exempt:** it starts normally, whatever the age of the mark, and clears it when healthy. The old version started by the guard is exempt too | P |
| Started as administrator | a Tabula with administrator rights **never downloads an update or starts an installer**, on no occasion, the recovery mode included. State `manual`, reason `administrator`: "Start Tabula normally to update.", with the download page. Reasons: the installer's file lies in a folder that ordinary programs of that user can write to, so one of them could gain these rights; and with another person's password the update would land in that person's folders. What was downloaded before waits for the next ordinary start. The app finds out by asking to open `HKLM\SOFTWARE` for writing; nothing is written. A test build may look away, because a hosted runner works as administrator (V, built in step 3). Where every program has these rights (user account control switched off, or Windows' built-in administrator account) the sentence cannot be followed: there the download page is the way, and the help must say so |
| WebView2 | not touched by an update. `minimumWebview2Version` **must not be set**: it would start an update of the web view that asks for administrator rights (V, review) | V, rule P |
| ARM64 | the installer runs in emulation, the app is native | V [15a] |

The data folder is separate from the program folder, so an installer never touches data.

### 5.5 When something goes wrong (P)

| Fault | Result |
|---|---|
| Download interrupted, wrong size | file deleted; two more tries by itself; then error `download` |
| Signature of the file wrong | file deleted, error `verification`; that version is not tried by itself for 7 days. Never "install anyway" |
| Manifest signature, channel or sequence wrong | the second address is asked; otherwise as "no contact" |
| Installer did not start or failed | at the next start the running version is compared with the mark. Still the old one: error `installer`, "The update didn't work. Nothing was lost." After two failures of the same version: state `manual` |
| Power cut, or the computer switched off right after quitting | Windows files are replaced one by one, so the program can be damaged (V [18]). Data is not. Remedy: the installer from the download page. Test 9 measures how long this window is |
| New version crashes at start | section 5.7 |
| New version starts but is bad | fixed by a higher version. **There is no automatic way back to the old one**: the plugin has none on Windows, and an older program may only read the newer data |
| Security software removed the file or blocks the start | error `blocked`, with the download page |

### 5.6 Contract between Rust and the interface (P)

All work happens in Rust. **No `updater:` or `process:` permission is given to any window**; Rust can restart the app itself (V [6]). The TypeScript types are generated from the Rust types, like the other commands. Times are milliseconds since 1970, sizes are bytes.

```ts
type Channel = "stable" | "beta";
type UpdateState =
  | "idle"         // nothing known to be newer; also "up to date"
  | "checking" | "available" | "downloading"
  | "ready"        // downloaded, the student has not answered
  | "scheduled"    // "Later": installs on the next occasion
  | "preparing"    // steps 1-8 of 5.3
  | "failed"
  | "manual"       // this app cannot update itself
  | "disabled";    // development or test build
type UpdateError =
  | "offline" | "server" | "clock" | "download" | "verification" | "diskSpace"
  | "unsaved" | "busy" | "backup" | "installer" | "blocked" | "internal";

interface UpdateStatus {
  revision: number;                    // rises with every change; older records are dropped
  state: UpdateState;
  current: { version: string; channel: Channel; commit: string };
  offer: null | {
    version: string; channel: Channel; bytes: number;
    lines: string[];                   // notes in the language of the interface, else English; the popover shows the first three
    linesLanguage: string;             // differs from the app language when not translated
    publishedAt: number; security: boolean };
  progress: null | { done: number; total: number };
  quiet: boolean;                      // download started by itself: the foot shows nothing
  hidden: boolean;                     // "Later" on "available": no foot line for 3 days
  thenRestart: boolean;                // "Update now" on a security update: install as soon as downloaded
  waitReason: null | "askFirst" | "metered";
  error: null | { code: UpdateError; retryAt: number | null;
                  neededBytes: number | null; freeBytes: number | null };
  manualReason: null | "notWritable" | "repeatedFailure" | "keys" | "administrator";
  lastCheckedAt: number | null;        // last manifest with a valid signature
  newestManifestAt: number | null;     // its sequence as a time
  checkedByHand: boolean;
  security: null | { minimum: string; onlineOff: boolean };
  updatedFrom: string | null;          // toast "Updated to …" still to be shown
  updatedWhileClosed: boolean;         // installed from the tray: the other toast text
  options: { automatic: boolean; dailyCheck: boolean; channel: Channel };
  automaticAvailable: boolean;         // false while dailyCheck is off: the switch is disabled
}
interface NotesEntry { version: string; publishedAt: number; lines: string[]; language: string }
```

| Command | Request | Answer | Allowed in |
|---|---|---|---|
| `update_status` | `{ language }` | `UpdateStatus` | always |
| `update_check` | – | status, now `checking` | idle, available, failed, manual |
| `update_download` | – | status, now `downloading` | available; failed with offline, server, clock, download, verification, diskSpace |
| `update_later` | – | status | ready → scheduled; available → hidden for 3 days |
| `update_restart` | – | status | ready, scheduled; for a security update also available and failed: downloads first |
| `update_prepared` | `{ token, result: "ready" \| "unsaved" \| "cancelled" }` | – | only as the answer to `update-prepare` |
| `update_set_options` | `{ automatic, dailyCheck, channel }` | status | always but preparing |
| `update_notes` | `{ language }` | `NotesEntry[]`, newest first: compiled-in list of past versions, plus the offer | always |
| `update_open_page` | `{ page: "download" \| "release" }` | – | always; the addresses are compiled in: GitHub's `/releases` now, the project's page later (V, built in step 1) |
| `update_seen` | – | status, `updatedFrom` null | after the toast |

**Language of the notes** (V, built in step 1): that of the interface, else English; the system's until the interface has said it. The interface calls `update_status` again after a language change.

A command in a state where it is not allowed changes nothing and answers with the present status. A command never fails for update reasons: these are in `error`.

**Events:** `update-changed` with the whole `UpdateStatus` (progress at most four times a second); `update-prepare` with `{ token, reason: "restart" | "quit" | "tray", deadline }`.

**Transitions.** S = student through a command, R = Rust.

| From | To | By | On |
|---|---|---|---|
| idle, available, failed, manual | checking | S, R | `update_check`; 5.1. `ready` and `scheduled` are checked silently and stay |
| checking | idle | R | nothing newer, or not yet this computer's stage |
| checking | available | R | newer, and automatic off (`askFirst`) or metered (`metered`) |
| checking | downloading | R | newer, automatic on; `quiet` = true |
| checking, available, downloading, failed, manual | idle, then checking | S | a change of channel (V, built in step 1) |
| checking | failed / the state before | R | failure of a check by hand (`offline`, `server`, `clock`) / of a silent check |
| checking | manual | R | `manualOnly`, no write access, two failed installations, administrator rights (also at the start) |
| available | downloading | S, R | `update_download`, `quiet` = false; or connection no longer metered, or automatic switched on |
| downloading | ready | R | verified and stored |
| downloading | failed | R | `offline` (tries again by itself, within the limits of the next row; a TLS error is not "offline"), `download` after three tries, `verification`, `diskSpace`. **With a verified version waiting: back to `ready` or `scheduled`**; an error is shown only if the student had asked (V, built in step 1) |
| failed: offline | downloading | R | after 5 minutes, doubling up to 4 hours; never with the daily check off; a quiet one only with automatic on; on a metered connection → `available`, `metered` (V, built in step 1) |
| failed, any other | downloading / checking | S | Retry, Download again, Try again |
| ready | scheduled | S | `update_later` |
| available, failed | downloading, `thenRestart` | S | `update_restart`, only for a security update |
| downloading, `thenRestart` | preparing | R | verified and stored |
| available, `hidden` | available | R | 3 days are over, or a newer version |
| ready, scheduled | preparing | S, R | `update_restart`; quit, tray, next start |
| ready, scheduled | downloading or available | R | a newer version replaces the waiting one |
| ready, scheduled | idle | R | withdrawn, or the channel was changed and does not offer it |
| preparing | the state before, with `error` | R | `unsaved`, `busy`, `backup`, `offline` (left the channel, new one not reachable) (V, built in step 1); after the window was opened from the tray without an error |
| preparing | failed | R | `installer`, `blocked`, `verification`, `internal` (V, built in step 1) |
| preparing | (process ends) | R | the installer runs |
| after the start | idle, `updatedFrom` and `updatedWhileClosed` set | R | the mark says "to X", and X is running and healthy. **X never ends because of its own mark**, however young it is (5.4) |
| after the start | failed: installer | R | the mark says "to X", the old version is running, and the mark is older than 3 minutes or the guard started it |

**The two switches.** `automatic` depends on `dailyCheck`. While `dailyCheck` is off, Rust treats `automatic` as off, whatever is stored, and reports `automaticAvailable: false`; the interface shows the switch off and disabled, with the reason. The stored value is kept and applies again when `dailyCheck` is switched on. A request that sets `automatic` while `dailyCheck` is off changes only `dailyCheck` and `channel`. A check by hand then leads to `available`, never to a download by itself.

`automatic: false` means: look daily, download only on a click. What was downloaded then installs like any other. Switching it off during a quiet download drops the download and leads to `available`, or back to `ready` or `scheduled` when a verified version is waiting (V, built in step 1).

**Kept across restarts**, in `updates/state.json`, written to a temporary name and renamed. It is **not** in the database, because 5.7 needs it before the database opens: options; highest sequence per channel and key; whether a spare-signed manifest was seen; last success; stage number; the waiting version with its manifest and file name; `ready` or `scheduled`; hidden until; failures per version; `securityMinimum`, versions held for 7 days, and when a channel was last found empty (V, built in step 1); the mark "installing"; the start marks of 5.7; the toast still to show. `checking`, `downloading`, `preparing` and `failed` are not kept: they become `idle`; a known version without a file returns as `available`, unless its file was refused (V, built in step 1). A missing or damaged file means defaults; the highest sequence then starts at the build time compiled into the app. A manifest signed before the app was built is never newer news, so it counts as "nothing new".

**Configuration**, in a separate `tauri.release.conf.json` added with `--config` (merging is V [19]), so ordinary and test builds need no key:

```json
{ "bundle": { "createUpdaterArtifacts": true, "windows": { "allowDowngrades": false, "nsis": { "installMode": "currentUser" } } },
  "plugins": { "updater": {
    "pubkey": "<main public key>", "requireSignedVersion": true, "windows": { "installMode": "basicUi" },
    "endpoints": [ "https://github.com/simon01920/tabula-desktop/releases/download/updates/latest-stable.json" ] } } }
```

The plugin refuses to start without an address (V [3]), although the app fetches the manifest itself. Both addresses per channel, the manifest key and the spare key are in Rust.

### 5.7 Recovery when the app does not start (P)

A version that dies before Today is drawn would never reach the check of 5.1. So the check must be possible **before the web view and the database**.

**Detecting it**

1. **Lock first.** The program takes an operating-system lock on `updates/run.lock` and keeps it until it ends; the system releases it even after a crash. A copy that does not get the lock **reads and writes no marks**, opens no store, hands over to the running copy as today, and ends. So impatient second and third clicks during a long migration count as nothing. Recovery mode holds the same lock.
2. **Then the mark:** version, time, visible or hidden.
3. **The mark is cleared by a healthy start**, or when the app ends in an orderly way before that, also at shutdown.
4. A mark found by the next copy that gets the lock is one **abnormal end**: a crash, a hang ended by the watchdog or the student, a power cut. **Two in a row of the same version → recovery mode** instead of the third start. A healthy start or a new version resets the count.

| Start | Healthy when |
|---|---|
| Visible | Today is drawn and usable |
| Hidden in the tray (after an update, or with the computer) | database open and migrated, tray icon there, reminders planned, and 60 seconds have passed. **No window is needed** |
| First opening of the window after a hidden start | a new mark is written when the window is made and cleared when Today is usable, so a broken interface is found here too |

"Healthy" also is the moment for "Updated to …", for emptying the folders of 5.2 and for deleting the guard.

**Recovery mode.** No web view, no database, no tray, no reminders: a plain system dialog with texts compiled into Rust in all 13 languages.

> **Tabula could not start twice in a row.** Your data has not been changed.
> [Look for a repaired version] [Start anyway] [More…]

| Button | Does |
|---|---|
| Look for a repaired version | the same code as the normal check: manifest, signature, channel, sequence, but no stage. Newer version found: "Version 0.5.2 is available (24 MB). Install it?", download, verify, install with the progress window, start again. The backup step copies the database files as they are, without opening them. Nothing newer: says so, with the download page |
| Start anyway | one ordinary start |
| More… | Download page · Show my data and backups (opens the folder in the file manager) · Close |

**What works at which depth**

| What is broken | What still works | Mark |
|---|---|---|
| Interface, database, migration, reminders | the whole recovery mode | P, test 13 |
| Web view or its runtime | expected: the whole recovery mode, because it opens no window | **U**, test 13 |
| Tauri itself fails to build | dialog without the update button: download page and data folder, opened by the system | P |
| The program file does not run at all: damaged, blocked by security software or Smart App Control | **nothing inside the app can help.** Only the installer from the download page. The website therefore has a page "Tabula does not start", with the installer and the place of the data | – |

**What is known.** System dialogs need no web view: the app already shows one when its web view cannot start. Three own button texts need the `common-controls-v6` feature of `rfd` on Windows (V [25]). The updater plugin needs a Tauri app object (V [3]), so recovery mode builds a minimal Tauri app **without a window**; the main window is created from Rust, not by the configuration, so none appears. Whether Tauri starts without the web view runtime is not known.

This code is kept small, uses nothing of the planner, and is covered by test 13 in every release.

## 6. Interface

**Drawn and approved by the owner on 2026-12-30** ([../DECISIONS.md](../DECISIONS.md)). The drawings are concepts in a private folder; this section describes them in words, and behaviour that is not drawn is marked **not drawn**. Look and measures belong to DESIGN_SYSTEM.

**Places**

- **Sidebar foot.** The words take the place of "Saved locally", under the lesson countdown, with a small dot; the settings button gets the same dot. Nothing moves or changes size. Trouble with saving or sync always wins the place. With the sidebar closed: a dot on the sidebar button, with a text for screen readers.
- **Popover** above the countdown, opened by a click on the foot line. Not a dialog: the page behind stays usable.
- **Settings → Updates.**
- **Banner** under the title bar, for security updates only.
- **Never:** a window that opens by itself, a dialog, a system notification while the app runs, a sound, a taskbar badge. Exceptions: the small progress window of an installation at the next start (5.3), the notice of 5.4, the guard's dialog when Tabula cannot be brought back (5.3), and the recovery dialog (5.7).

| State (5.6) | Foot | Popover | Buttons |
|---|---|---|---|
| idle, checking, quiet download | "Saved locally" as always | – | – |
| `available` | "Update available" with dot; not while `hidden` | "Tabula 1.4.0 is available", size and channel, three lines of notes, "All changes" | Later · Download |
| `downloading`, not quiet | "Downloading" and a **thin progress line** | "6 of 14 MB", 43 %, "You can keep working" | Close |
| **`ready`** | **"Update ready"** with dot | "Tabula 1.4.0 is ready", size and channel, three lines, "All changes", **"Your notes are saved first."** | Later · **Restart to update** |
| `scheduled` | "Installs later", no dot | "Installs when you quit Tabula, or later while its window is closed." "Your notes are saved first." | Close · Restart now |
| `preparing` | "Preparing the update" (not drawn) | – | – |
| `failed`: offline | "Waiting for internet" | With the daily check on: "The update waits. Tabula tries again by itself when you are online." With it off: "The update waits. Check again when you want." | Close · Try now |
| `failed`: download, server | "Update failed" | "The download stopped. You still have version 1.3.2 and can keep working." | Close · Retry |
| `failed`: clock (not drawn) | "Update failed" | "Check the date of this computer" | Close · Try again |
| `failed`: verification | "Not installed" | "Tabula could not confirm that the file is genuine, so it was not installed. Nothing changed." · "What this means" | Close · Download again |
| `failed`: diskSpace | "Low disk space" | how much is needed and how much is free | Close · Try again |
| `failed`: installer, blocked, internal (not drawn) | "Update failed" | "The update didn't work. Nothing was lost." / "Your security software stopped the update." | Close · Download page |
| `manual` (not drawn) | "Update by hand" | why, one sentence | Close · Download page |
| `error` unsaved, busy, backup (not drawn) | unchanged | one line in the popover: "Tabula is still finishing something. Try again in a moment." | as before |

After the update: a toast, once, 10 seconds, with the one action "What's new": "Updated to 1.4.0", or, when `updatedWhileClosed` is set, "Updated to 1.4.0 while the window was closed" as soon as the student opens the window. `update_seen` follows.

**The drawings are corrected** (reworded for the app that rests in the tray, switch for the daily check added). The words in this section are those of the drawings.

**Settings → Updates**

- Version, last check, "Check for updates". The line and the button change for checking, up to date ("You are up to date, checked a minute ago"), found, and failed.
- Switch **"Install updates automatically"**. On: "Downloads in the background. Installs when you quit, or later while the window is closed. Tabula never restarts while you are using it." Off: "Tabula tells you about an update and waits for you to download it." While the daily check is off, it is disabled: "Turn on “Look for updates once a day” to use this."
- **Channel** Stable / Beta: "Beta gets new things first and can have faults. If you go back to Stable, you keep this version until Stable catches up."
- **What's new:** changes of this and earlier versions.
- Switch **"Look for updates once a day"**, because PRIVACY promises that the check can be turned off. On: "GitHub sees your internet address. No name, no account, nothing about your notes." Off: "Without this Tabula cannot tell you about security problems. You can still check by hand." After 30 days without a verified manifest: "No news since 1 March".

**Security update** (`security` set): a banner under the title bar: "Security update needed. Version 1.4.1 closes a security problem. You can read and write as usual, but online features are off until you update." Buttons: "What was fixed" · "Update now". It stays, without "Later", but takes no place from the page's controls and blocks nothing. It differs by place, shield, words and frame, not by an alarm colour. Offline, it says that the update needs the internet once. The foot says "Update needed".

**Rules**

- While the student types, nothing new appears; it waits for a pause. Not in focus mode, full screen or a review session either; the security banner waits only for the pause.
- "Later" on `ready` leads to `scheduled`; on `available` it hides the foot line for 3 days. Settings always shows the truth.
- **Copy for "Waiting for internet"**, chosen by `options.dailyCheck`: on, "Tabula tries again by itself when you are online."; off, "Check again when you want.", because then nothing is tried by itself (5.6).

**Accessibility**

| Element | Rule |
|---|---|
| Foot line | a button with its full text as name ("Update ready, Tabula 1.4.0"); F6 to the sidebar, Tab, Enter; never colour or the dot alone |
| Popover | focus starts on the popover itself, **not** on "Restart to update"; Tab moves inside; Esc closes and returns to the line |
| Announcements | once, politely, when typing pauses: available, ready, scheduled, failed (offline only if the student started it), updated. Progress: start and end, never each percent. "Preparing the update" at once, when the page stops taking input |
| Progress | `role="progressbar"` with values; with reduced motion the line moves in steps of 10 % |
| Banner | reached first with F6; announced once, before other messages |
| Toast | `role="status"`, F6 reaches it, Esc closes; longer while the pointer or focus is on it |
| Reduced motion | nothing slides, the spinner stands still, the words stay |
| Recovery dialog | the system's own, so readers and scaling work |

**Texts** go through the text layer in all 13 languages: whole sentences, placeholders for version, size and date, proper plurals. The texts of 5.4 and 5.7 are compiled into Rust from the same source. Release notes: the owner writes English and Slovak; other languages show English, marked with its language. Two to five short lines for students; the first three stand in the popover.

## 7. Release pipeline (P)

`.github/workflows/release.yml`, started by a tag `v*`. All actions pinned by commit, as in CI. Workflow default: `permissions: contents: read`; each job gets only what the table names.

| Job | Does | Secrets, extra permissions |
|---|---|---|
| 1 `check` | tag = version in the app; the commit is on `main` and CI is green for it; version higher than every release; database version not lower (3.6); notes in English and Slovak exist; licence notices are in the bundle; shows commit, branch and CI result in the summary the owner reads before approving | none |
| 2 `build` × 3 | `windows-2025` (x64), `windows-11-arm` (ARM64), `macos-15` (ARM64), as in CI. `--bundles nsis`, on macOS `app,dmg`. Signed for the updater with a **throw-away key pair that the job makes itself** at run time and that disappears with the runner, only so that the updater files are made. A small start test of the installed app | none; later the operating system's signature, see below |
| 3 `sign` | environment **`release`**, waits for the owner's approval. (a) Installs **only** `@tauri-apps/cli` in the exact version of the lock file, integrity checked, install scripts switched off, before any secret is present. (b) Downloads the artefacts, discards the throw-away signatures, signs again with `tauri signer sign --app-version X` (V [11]) and signs the beta manifest; **on the first run also a first `latest-stable.json`**. (c) A small checker built from the app's own verification code verifies every file and the manifest with the public keys of the app. (d) `SHA256SUMS`, SBOM, attestations | main and manifest key, as environment values **of step (b) only**, never as command-line options; `id-token: write`, `attestations: write` |
| 4 `publish` | draft release with all files, then published as pre-release (from then on immutable); uploads `latest-beta.json` and reads it back. **First run:** uploads `latest-stable.json` too. It has version 0.0.0 and no platforms, so it offers nothing newer until the first stable release, and 3.4 holds from the first day. An existing stable manifest is never touched here; only `promote.yml` changes it | `contents: write` |

`promote.yml`, started by hand, environment **`stable`**, approval again: copies the entry from beta to stable with a new sequence, signs it with the manifest key, uploads it, reads it back and checks it, marks the release as latest. The same workflow changes the stage and withdraws a version. Secrets: manifest key. Permission: `contents: write`.

- **No private key ever lies in the repository**, not even a test key. Test builds make a throw-away pair inside the job; real releases get their keys only from the protected environments.
- **Why sign in a job of its own:** the build runs code of hundreds of packages, and none of them should be able to see the key. It protects the **key, not the content**: a hostile package can still change the program that is then signed.
- **The approval is the real barrier.** The workflow comes from the tagged commit, so whoever can push a tag can also change job 1. Therefore a repository rule lets only the owner create tags `v*`, both environments accept only tags `v*` or `main`, and administrator bypass is off. Self-approval stays allowed, since there is one person.
- **Signature of the operating system: inside the build, not after it.** The Windows installer packs the program and an uninstaller while it is being made. Signing the finished installer would leave the installed program unsigned, and Smart App Control looks at every program file (V [14]). So signing runs through `signCommand` (V [15]), which Tauri calls for each file. If the credential must not be in the build job, the job is split: compile without bundling, then sign and bundle in an approved job. On macOS the `.app` is signed and notarised first, then packed. Always **before** the updater signature.
- **Formats:** NSIS on Windows (no MSI: a second updater format, made for administrators); DMG for the first installation and `.app.tar.gz` for updates on macOS.
- **Provenance:** GitHub attestations link each file to workflow and commit, are free for public repositories (V, review) and are checked with `gh attestation verify` (V [21]). They say where a file came from, not that it is safe. **Bit-identical rebuilds are not promised**; the About page names the commit.
- **Forks and pull requests** reach neither environment.

**Blocked until:** the owner has confirmed **product name and app identifier**. The name fixes the installation folder and the uninstall entry, so a later change leaves a second copy beside the old one (V, review); the identifier fixes the data folder ([../DEVELOPMENT.md](../DEVELOPMENT.md)). Also: licence notices are inside the installed app ([RELEASE_TEST_MATRIX.md](RELEASE_TEST_MATRIX.md) §8); the keys exist.

## 8. Test plan

No real release and no real key. `tools/update-server` is a small local server with throw-away keys that **each test makes in memory**, so the secret scan needs no exception (V, built in step 1). It serves manifests and files and can misbehave on command: cut the connection, stay silent, send wrong bytes, old manifests, HTTP errors, redirects, slow data.

The test build talks to `http://127.0.0.1`: under the existing `dev-switches` feature the Rust code sets other addresses, the throw-away public keys and a client that allows HTTP to that one host. Without the feature this code does not exist; a gate proves that no release configuration switches it on.

Tests 1–8 and 14–16 need no window. Tests 9, 11 and 13 start **installed release builds**, which have no switch for the second screen: they run in CI or in a virtual machine, never on somebody's desktop ([../DEVELOPMENT.md](../DEVELOPMENT.md)).

| # | Test | Pass | Where |
|---|---|---|---|
| 1 | Newer version, right signatures | downloaded, verified, state `ready` | unit, CI all targets |
| 2 | Changed file; other key; empty signature | refused, file deleted, `verification` | same |
| 3 | Manifest announces 0.9.0 with the file of 0.4.0 | refused: signed version differs | same |
| 4 | Same or older version; lower `databaseSchema`; `http:` address or redirect to `http:` | not offered | same |
| 5 | Connection cut at 1, 50, 99 %; silent server (the limit of 5.1: 2 minutes plus the size at 32 KB/s); disk full; endless file; metered connection | no half file is ever `ready`; every time limit ends; next try works; metered waits | same |
| 6 | Stage 25: numbers 25 and 26; withdrawn after the download | taken / not taken; file deleted before installing | same |
| 7 | **Roles:** program signed by main, spare, **manifest key**, unknown key; manifest signed by manifest key, spare, **main key**, unknown key. **Change of keys:** hand-over, next release, then one signed with the old key; a **late computer** that meets only the old address, over one and over two changes | accepted, accepted, refused, refused, for both kinds; accepted, accepted, refused; the late computer reaches the present version | same |
| 7a | **Leaked manifest key:** sequence 10 years ahead; 1 day ahead; then a spare-signed manifest with a **lower** sequence; then the thief's again; computer clock 2 years behind | refused and not remembered; accepted; accepted and outranks; refused; no update, message about the date | same |
| 8 | Manifest unsigned, changed, signed by the wrong key, of the **other channel**, with a **lower sequence**, genuine but listing a withdrawn build after a newer one was seen; 5 MB large; HTML in the notes; platform missing; first address answers with a web page | refused, second address asked; notes as plain text; platform missing = nothing new | same |
| 9 | Real installation 0.1.0 → 0.1.1 by restart, on quit, from the tray, at the next start; then with the app started again at once; then with a start argument | right version runs; place, or hidden state, is back; **no administrator prompt**; no argument repeated; one notice when started too early; seconds noted. **Installer made to fail** after a tray occasion: the old version is back, hidden, within 4 minutes, and plans reminders; guard blocked: no installation | CI; VM |
| 10 | Update during typing, a save, a backup, with an open form; tray occasion with each condition of 5.3 broken in turn; window opened during steps 1–6 | nothing lost, or the update waits; no restart | app test with a fake installer |
| 11 | Kill the installer; switch the VM off during it and right after quitting | old or new version starts, or the reinstall works; `integrity_check` ok | Windows VM |
| 12 | Update with a migration; with a migration that fails | backup exists; data as before; message | CI |
| 13 | **Broken 0.1.1** that ends (a) before the web view, (b) in the migration, (c) in the interface, (d) hangs; repaired **0.1.2** on the server | after two abnormal ends the dialog; 0.1.2 found, verified, installed from it; data intact. Not counted: quick closing, **five clicks during a slow migration**, shutdown after a hidden start whose window was never opened. Counted: a crash when the window is first opened after a hidden start. Web view runtime missing: the dialog still works | Windows VM and CI, macOS CI. A program file that does not run at all: only the download page, checked by hand |
| 14 | Old version opens data of the new one | read-only | exists in the store's tests |
| 15 | Start-up time and memory with the check on; peak while downloading 40 MB | no slower; peak reported | `scripts/perf.mjs` |
| 16 | Network capture of three days (clock moved) | one check a day, none at the other starts; only GitHub, `release-assets.githubusercontent.com` and, if asked, the reserve address; no identifier, no version in the check | by hand |
| 17 | Contract: every transition of 5.6 from a table, every command in every state; every state of section 6 by keyboard and screen reader, light and dark, longest language | as described | unit; renderer test with a fake status; by hand |
| 18 | Whole pipeline in a separate **public** throw-away repository with throw-away keys (required reviewers exist only for public repositories on the free plan, V [12]): `updates` release, then immutability on, tag, approval, beta **and the first stable manifest**, a second beta, promote, stage, withdraw | the app follows each step; before the first promotion an app on stable says "You are up to date", and the second beta leaves the stable manifest alone; version files locked, manifests changeable; a build step that prints its environment finds no key | once before the first release |

**Known gaps:** no Mac and no ARM computer for hands-on checks. CI proves installation, not what a student sees.

## 9. For the owner

| # | Choice | Recommended | Alternative | Cost | Decide by |
|---|---|---|---|---|---|
| UP-1 | Create the keys (below) | three pairs; main and manifest key also in GitHub's protected environment | main key **only** on your own computer, each release signed by hand: safer if your GitHub account is taken over, about 5 minutes more each time | 20 minutes, two USB sticks | before the first test release |
| UP-2 | Signing for Windows and Apple | **after the first unsigned test release**: then ask SignPath about the logo and the paid plans, and decide; Apple when a Mac version is really offered | a paid Windows certificate in your own name | free if SignPath accepts, otherwise up to about US$300 a year / Apple about US$99 a year (**price not confirmed by the review**) | before a public beta |
| UP-3 | Channels | stable and beta | one channel; every fault reaches everyone | free | with the first release |
| UP-4 | Install by itself or ask first | **Decided 2026-12-30, as drawn: automatic, on by default**: on quit, and silently while Tabula rests in the tray and nothing is due. Students can switch it off; the owner can still change the default | on quit only: most students would stay on old versions, because closing the window does not quit | – | decided |
| UP-5 | Hosting | GitHub, second address reserved on your own domain | Cloudflare from the start | free | before the first release: the addresses are built into every installed app |
| UP-6 | **Product name and app identifier**: "Tabula Desktop", `sk.simondev.tabula.desktop` | confirm both, or change them now | – | – | before the first installer. Later, a new name leaves the old copy installed, and with a new identifier the app no longer finds its data (the files stay) |
| UP-7 | The drawn interface: quiet line and popover, banner only for security, no window that opens by itself. The drawings are corrected ("never restarts by itself" reworded, switch "Look for updates once a day" added) | **Decided 2026-12-30: approved.** "yes the A, sidebar footer is good and for important updates that message line is also good build it" | you asked for "pop ups": a window that opens when an update is ready; it would interrupt work | – | decided |

**Creating the keys.** Do this yourself, on your own computer, in PowerShell, inside `apps/desktop` of the repository. `E:` is an example for a USB stick. The program asks for a password; use a different long one for each key.

```powershell
pnpm tauri signer generate -w E:\tabula-keys\main.key
pnpm tauri signer generate -w E:\tabula-keys\manifest.key
pnpm tauri signer generate -w E:\tabula-keys\spare.key
```

Each command makes a private file (`main.key`) and a public one (`main.key.pub`). Then:

1. Copy the folder to a **second** stick and keep it somewhere else. Test the copy: sign any small file with it, for example `pnpm tauri signer sign -f F:\tabula-keys\spare.key test.txt`. It asks for the password and must succeed, for each of the three.
2. Passwords: in the password manager, and the one of the spare key also on paper with the second stick. One place for all three would be one point of failure.
3. On GitHub: a passkey for your account. Settings → Environments → new environment `release`: yourself as required reviewer, only tags `v*`, and **"Allow administrators to bypass" off**. The same for `stable`, with the branch `main`. Settings → Rules: only you may create tags `v*`.
4. Store the **main** and **manifest** keys there. The commands without a file ask for the password:

```powershell
cmd /c "gh secret set TAURI_SIGNING_PRIVATE_KEY --env release --repo simon01920/tabula-desktop < E:\tabula-keys\main.key"
gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD --env release --repo simon01920/tabula-desktop
cmd /c "gh secret set MANIFEST_SIGNING_PRIVATE_KEY --env release --repo simon01920/tabula-desktop < E:\tabula-keys\manifest.key"
gh secret set MANIFEST_SIGNING_PRIVATE_KEY_PASSWORD --env release --repo simon01920/tabula-desktop
```

   Repeat the last two with `--env stable`.

5. Give only the three `.pub` files to the project. They are public.
6. **Never** paste a private key or a password into a chat, an issue or a file in the repository. The spare key never goes to GitHub.

## 10. Order of building

| Step | Work | Tier | Needs |
|---|---|---|---|
| 1 | Types and transitions of 5.6 with a fake status; update logic in Rust with `tools/update-server`; tests 1–8 and the contract part of 17. **Built, reviewed** | Opus | nothing |
| 2 | Interface states and texts against the fake status | Sonnet | the types of step 1 (there); UP-4 and UP-7 (decided) |
| 3 | Restart, quit, tray, next start, marks; recovery mode; the client for `http://127.0.0.1` under the `dev-switches` feature (section 8), never in a published release; tests 9–15 | Opus | 1 |
| 4 | `release.yml`, `promote.yml`; test 18 | Sonnet, reviewed by Opus | 1 |
| 5 | First beta for the owner's own computer | lead | 3, 4, UP-1, UP-5, UP-6, licence notices |

## 11. Not verified

- How Windows, Smart App Control and common antivirus programs treat an unsigned update started by the app.
- That a minimal Tauri app without a window runs when the web view runtime is broken or missing (5.7, test 13).
- The installer options of 5.4 set by the app itself, and how long a silent installation takes (test 9).
- macOS: prompts after an update of an ad-hoc signed app; its flag for metered connections.
- Whether re-signing an artefact built with another key works in every case. The signature is a separate file, so it should (test 18).
- SignPath's answer on the logo and the paid plans. **Apple's price (US$99 a year) was not confirmed by the review**; check it on Apple's page before deciding.
- That security software leaves the guard of 5.3 alone. **Open point:** a one-time task of the Windows task scheduler, under a fixed name, could start the **installed** program after four minutes and be deleted at the next healthy start. It needs no copied program and no waiting process, but creating tasks is watched too. The guard stays until both have been measured (review of step 3).
- The time limit per download attempt (5.1) on real HTTPS, with and without antivirus web scanning.
- The Windows ARM64 and macOS builds of step 1.
- **Built, never run:** installed test builds that talk to the server on `http://127.0.0.1`. With the feature `dev-switches` they read its address and keys from `update-site.json` in the app's data folder; a published build does not contain this. Only the workflow `update-install.yml` uses it, and it has not run yet.
- Steps 4 and 5 of section 10 are not built.

## Sources (read 2026-12-30)

1 [crates.io: updater](https://crates.io/crates/tauri-plugin-updater), [tauri-cli](https://crates.io/crates/tauri-cli) · 2 [Tauri: Updater](https://v2.tauri.app/plugin/updater/) · 3 [plugin source, `updater.rs`](https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/updater/src/updater.rs) · 4 [plugin source, `config.rs`](https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/updater/src/config.rs) · 5 [tauri-cli changelog, 2.12.0](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-cli/CHANGELOG.md) · 6 [Tauri: Process](https://v2.tauri.app/plugin/process/) · 7 [GitHub: About releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases) · 8 [Cloudflare Workers pricing](https://developers.cloudflare.com/workers/platform/pricing/) · 9 [Supabase Storage pricing](https://supabase.com/docs/guides/storage/pricing) · 10 [GitHub: Immutable releases](https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases) · 11 CLI source, [`generate.rs`](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-cli/src/signer/generate.rs) and [`sign.rs`](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-cli/src/signer/sign.rs) · 12 [GitHub: Deployments and environments](https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments) · 13 [Tauri configuration source, `allow_downgrades`](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-utils/src/config.rs) · 14 [Microsoft: SmartScreen reputation](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation) · 15 [Tauri: Windows signing](https://v2.tauri.app/distribute/sign/windows/) · 15a [Tauri: Windows installer](https://v2.tauri.app/distribute/windows-installer/) · 16 [Tauri: macOS signing](https://v2.tauri.app/distribute/sign/macos/) · 17 [`AppHandle`](https://docs.rs/tauri/latest/tauri/struct.AppHandle.html) · 18 NSIS template, [`installer.nsi`](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi) and [`process.nsh`](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-bundler/src/bundle/windows/nsis/includes/process.nsh) · 19 [Tauri: Configuration files](https://v2.tauri.app/develop/configuration-files/) · 20 [CLI source, `bundle.rs`](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-cli/src/bundle.rs) · 21 [GitHub: Using artifact attestations](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations) · 22 [reqwest `ClientBuilder`](https://docs.rs/reqwest/latest/reqwest/struct.ClientBuilder.html) · 23 [SignPath Foundation terms](https://signpath.org/terms.html) · 24 [Microsoft: `NetworkCostType`](https://learn.microsoft.com/en-us/uwp/api/windows.networking.connectivity.networkcosttype) · 25 `rfd` 0.18 source, `message_dialog.rs` ([docs](https://docs.rs/rfd/0.18.0/rfd/))

"V, review" = checked by the independent reviewer, with sources in the [review](../reviews/2026-12-30-updates-spec.md).

Sources 3, 4, 5, 11, 13, 18 and 20 were read on the development branches. The reviewer compared them with the released tags `updater-v2.14.1` and `tauri-cli-v2.13.1`: every claim used here holds for the released versions.
