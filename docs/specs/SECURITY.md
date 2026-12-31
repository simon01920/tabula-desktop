# Desktop security plan

Status: P1 proposal, nothing implemented. Related: [PRIVACY.md](PRIVACY.md), [SYNC_CONTRACT.md](SYNC_CONTRACT.md), [ENTITLEMENTS.md](ENTITLEMENTS.md), [../ARCHITECTURE.md](../ARCHITECTURE.md), [RELEASE_TEST_MATRIX.md](RELEASE_TEST_MATRIX.md), [../TESTING.md](../TESTING.md), [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md), [READ_ALOUD.md](READ_ALOUD.md). Platform facts come from the sources at the end (read 2026-12-29); unproven behaviour is to be tested.

## 1. Trust boundaries (PROPOSED)

| Zone | Trusted? | Rule |
|---|---|---|
| Rust core | yes | only layer that touches files, database, keychain |
| WebView (Svelte, Tiptap) | **no** | assume a malicious note can run script; it gets only typed, narrow commands, never paths or SQL |
| Imported files, pasted content, share codes, URLs, deep links, synced operations from other devices | no | validate in Rust before storing or acting |
| AI-written pages (model HTML and CSS) | **no** | section 4.1 |
| Downloaded voice files | no until the hash matches | section 11.1 |
| Supabase | enforces access | RLS and Storage policies decide ownership; the client is never trusted for plan, quota or ownership |
| Edge Functions | yes | only holder of service role, Stripe, AI and store credentials |
| Other programs running as the same OS user | out of scope | keychain and local files cannot be protected from them |
| Public CI | pull requests untrusted | no secrets in PR jobs; signing keys only in a protected release environment |

## 2. Auth tokens

- Keychain (macOS) and Credential Manager (Windows) through `keyring-core` with the platform stores. Never localStorage, SQLite, files or logs.
- **Windows cap:** a credential holds at most 2,560 **bytes**, and a Supabase session JSON can exceed it. PROPOSED: store only what cannot be refetched (refresh token; access token stays in memory). Write raw UTF-8 bytes (string helpers may store UTF-16 and halve capacity; verify at M3). If a value still exceeds the cap, split into numbered entries with a header holding count and hash, write new entries before switching the header, and treat any mismatch as signed out.
- All networking and auth run in Rust ([../ARCHITECTURE.md](../ARCHITECTURE.md)): the WebView never talks to Supabase or any network host, and tokens never enter it, so injected script cannot read the session.
- Keychain unavailable or denied: stay signed out with a clear message; never fall back to plain storage.

## 3. Tauri capabilities per window (PROPOSED)

All app commands are callable from every window unless listed in `AppManifest::commands`, so list them there and write one capability file per window label. No `remote` entries. Only Rust or `main` creates windows.

| Window | Allowed app commands | Plugins / core permissions |
|---|---|---|
| `main` (planner, notes, settings, sign-in) | planner, notes, search, attachment-by-ID, import/export (Rust shows the file dialog), auth, sync, billing open, AI request, read-aloud and voice download/remove, support report | window-state, opener (https, mailto only), deep-link events; updates only through app commands ([UPDATES.md](UPDATES.md) §5.6) |
| `note-*` (extra note windows, if adopted) | read/write the opened page, its attachments, search; create a linked task (`/homework`: one Rust command inserts the task row and the note operation in one transaction) | window controls, opener (same limits) |
| `quick-add` (hotkey) | list subjects and next lessons; create tasks only (v1) | hide/close own window |
| `tray` (next lesson popover; optional, M2) | read today's lessons, "open in main" | none |
| print / PDF view (if added) | read one page | print only |
| AI page frame (an `iframe` inside the note's page area, served by `tabula-page:`; not a window) | **none** | none; no capability for its origin, no network |

Tray: M0 is a native menu and tooltip (no window, no capability file); the popover is M2 and optional. The icon is on by default with a Settings switch.

Not given to any window: fs, shell, sql, http plugins; `open-path`; arbitrary process start. Global shortcut and autostart are off until the user enables them in Settings, and are set from Rust.

## 4. Content Security Policy (PROPOSED)

```
default-src 'self'; script-src 'self'; style-src 'self';
img-src 'self' asset: http://asset.localhost data: blob:; font-src 'self';
media-src 'self' asset: http://asset.localhost; connect-src ipc: http://ipc.localhost;
object-src 'none'; frame-src tabula-page: http://tabula-page.localhost; base-uri 'none'; form-action 'none'
```

Tauri enforces CSP only when configured. No remote scripts, fonts or images (a remote image in a pasted note would leak the reader's IP). Tiptap and KaTeX may inject styles that break only in the **built** app: test there, and loosen `style-src` only, if needed. No devtools in release builds. Test AI audio playback through `asset:` in the built app.

### 4.1 AI-written pages

Model-written HTML and CSS may be displayed **only** inside the locked frame. The model writes no script; the only script is Tabula's fixed, hashed runtime. Detail (allow-list, headers, channels, tests): [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md) §5.

| Control | Summary |
|---|---|
| Allow-list parser | one versioned list; rebuild from the parsed tree, on the server and again in the app; model bytes are never stored or shown |
| Signature | the server signs page and list version; the signature names its key (key ID, stored with each page); the app shows only a verified page, checked at every display (also after sync, backup restore or import) |
| Key rotation | the new public key ships in the app before the server signs with it; old public keys are kept so stored pages still verify. Steps: [../SECRETS_MAP.md](../SECRETS_MAP.md) |
| Leaked key | withdrawn in an app update: pages signed with it are not shown and are not re-checked |
| Re-check (other list version) | the server first verifies the present signature with a key that is not withdrawn, so nobody can get a foreign page signed; rate limited, same size limits |
| Locked frame | `sandbox="allow-scripts"`, own protocol with its own policy (`default-src 'none'`), no commands, no network; messages from the frame are ignored; Rust serves only signed, checked pages by ID |
| Look-alikes and freezing | no inputs; border and label outside the frame; size and layout limits and a load timeout; a platform that fails the frame tests ships without pages |
| Outside the app | never opened by the operating system or served through `asset:`; every export carries the policy |

The parser and the frame are independent: either alone should stop a hostile page.

## 5. Filesystem, links, attachments

| Topic | Rule (PROPOSED) |
|---|---|
| Storage | database, attachments and backups in the local app-data folder, never a cloud-synced or network folder; per-account subfolders (section 8) |
| Scope | WebView has no filesystem permission; `asset:` scope limited to the current account's attachment folder; AI page files are kept outside that scope |
| Attachment names | files are named by their SHA-256; the original name is display text only (no path separators, control or bidirectional override characters) |
| Import/export paths | chosen in a native dialog opened by Rust; the WebView never passes a path |
| Links in notes | allow `https`, `mailto`; validate in Rust; reject `file:`, `javascript:`, `data:`, custom schemes and UNC paths; show the real destination before opening from imported or synced content |
| Opening attachments | **every file opens in its default program** (owner, 2026-12-30), also macro documents, web pages, source files and unknown types. **The app asks only before running programs, scripts and shortcuts**, once per file and device: "*setup.exe* is a program. Open it?" with Open, Show in folder, Cancel. List: §5.1 |
| How a file is opened | the WebView gets no file permission and no opener command for files. It calls our own command with an attachment ID; Rust finds the record in the current account, reads type from name **and** content (if they disagree, the stricter one decides whether to ask) and opens a **working copy** with the real name in a private folder, never the stored file: a program saving into it would break the hash |
| Working copies | a changed one is offered as "Keep the new version" (DATA_MODEL §3.1) and never deleted unasked; unchanged ones go at the next start; removing the account's data and switching accounts clear all, after asking about unsaved changes |
| "From the internet" mark | kept as `webMark` on the record; working copies and saved copies get the system's mark if the original had it or the file came by sync, so Office opens them protected |
| Showing files inside Tabula | viewers read untrusted files in a helper process or a closed frame with limits on time and memory. SVG only as an image element. Macros, outside links and data connections are never followed. Transcripts are shown as text, never as HTML |
| Size limits | proposed caps per file and per import, enforced before reading into memory |

### 5.1 Files the system would run

The question is asked **once per file**, in one plain sentence. The app asks before these types and no others; the owner can change the list (PROPOSED). An interpreted script counts as a script, because a double click runs it where its interpreter is installed.

| System | Types |
|---|---|
| Windows, programs and installers | `.exe .com .scr .pif .cpl .xll .msi .msp .mst .msix .msixbundle .appx .appxbundle .application .appref-ms .msu .jar` |
| Windows, scripts | `.bat .cmd .ps1 .vbs .vbe .js .jse .wsf .wsh .hta .wsc .sct .reg .inf .msc .chm .sh .py .pyw .pyz .pyc .pl .rb .rbw .tcl .lua .ahk .au3` |
| Windows, shortcuts | `.lnk .url .scf .library-ms .search-ms .settingcontent-ms .diagcab .rdp` |
| macOS, programs and installers | `.app .pkg .mpkg .jar`, and files without a known type that are marked executable |
| macOS, scripts | `.command .tool .terminal .workflow .action .scpt .scptd .applescript .sh .py .pyw .pyz .pyc .pl .rb .tcl .lua` |
| macOS, shortcuts | `.webloc .inetloc` |

**Without a question:** documents, also with macros (`.docm`, `.xlsm`), web pages (`.html`, `.svg`), source files that only open in an editor (`.c`, `.java`, `.ts`, `.css` …) and unknown types.

Windows' own check (`AssocIsDangerous`) may add types that are not listed, except disk images: opening one only shows its content.

## 6. Clipboard and paste

Paste goes through the editor schema: only known nodes, marks and attributes survive. Strip scripts, event handlers, styles outside the allowed formatting, iframes, forms, SVG and remote images (import pasted image bytes as local attachments instead). Links follow section 5. Word, Excel and web HTML are tested with fixtures. Copy puts plain text and sanitised HTML only, no internal IDs or account data.

## 7. Untrusted imports

Common rules: parse in Rust; cap size, counts and nesting; validate everything before writing; preview; apply in one transaction after a pre-import backup; a failed or cancelled import changes nothing; errors never echo content into logs.

| Source | Specific checks |
|---|---|
| Backup (`.tabulabackup`) | magic line, format and schema version (newer: refuse), declared byte count and SHA-256 (detects damage, **not** authenticity), 64 MB cap as on mobile, ID and reference validation; "replace" needs explicit confirmation |
| `.ics` | line and event caps, bounded recurrence expansion (proposed −1 to +2 years), no URL or attachment fetching, safe time zone handling |
| Markdown | raw HTML disabled, no remote image load, link rules, relative file references cannot leave the chosen folder |
| DOCX (only if approved for scope) | zip bomb and entry-path limits, no external entities or relationships fetched, macros and embedded objects ignored |
| Share codes and share links | size cap before and after decompression, strict schema, fresh IDs on import, user confirmation; never auto-import from a link |
| AI page in a backup, sync or import | signature verified, list version known, then section 4.1; otherwise not shown |
| Synced data | same schema validation as imports; a bad operation is quarantined and not applied. Later operations of the same note that depend on it are blocked too: the note opens read-only with the last valid state until resolved. Other data is not blocked |

Export to CSV neutralises formula prefixes.

## 8. Accounts, local caches, shared computers (PROPOSED)

- One database, attachment folder and search index per account, plus one "local, no account" profile. No query ever spans profiles.
- First sign-in with local data: ask "add my local data to this account" or "keep separate". Never merge silently (on a shared computer it may be someone else's).
- Switching: stop sync, close the database, clear in-memory state and WebView storage, then open the other profile. Late responses for the old account are discarded by comparing account ID.
- Sign-out: show unsynced changes first; offer **remove this account's data from this computer** (recommended default on a shared computer) or keep it, locked behind signing in again. Keeping means anyone with the same OS login can still read the files; say so.
- Always on sign-out or deletion: delete keychain entries, cancel OS-scheduled reminders (they outlive the app), clear tray, recent items and cached entitlements.
- The real protection between people is separate OS user accounts; tell shared-computer users this.

## 9. Sign-in callback and return from checkout

System browser only, PKCE flow. The code is valid 5 minutes, single use, and needs the verifier stored on the same device.

| Method | Return route |
|---|---|
| Email code (6 digits, 1 h) | typed into the app. No redirect. **Default** |
| Google, Apple | loopback `http://127.0.0.1:<random port>/callback/<nonce>`; bind to 127.0.0.1 only, accept one matching request, time out after 5 minutes, show a plain "return to Tabula" page. Supabase allow-list port pattern must be tested |
| Email links (verify, magic link, password reset) | https page with "Open Tabula" → `tabula://auth/callback`; verifier kept in the keychain so a closed app can finish |
| Stripe Checkout / Portal | https success page → `tabula://billing/return`. **Grants nothing**: entitlement comes only from the verified webhook; app re-checks on open and focus |

| Case | Behaviour |
|---|---|
| App running | single-instance plugin forwards the link to the running window |
| App closed | deep link starts it and is read at startup; a loopback sign-in cannot finish: restart sign-in |
| Duplicate callback | second use ignored; code already spent |
| Cancelled | listener closes, card returns with "cancelled", nothing stored |
| Expired or wrong nonce/verifier | rejected; offer retry |
| Link opened on another device | explain: finish on this computer, or use the email code |
| Signed in as A, callback for B | never switch silently; ask |
| Forged `tabula://` URL | any program can send one: accept known paths only, never perform an action or carry secrets beyond the PKCE code |

macOS deep links work only from a bundled app in `/Applications`; test there.

### Account flows (PROPOSED)

Passwords exist but are **optional**. Default: a 6-digit code or link by email ("no password needed"). A student may set a password in account settings; the sign-in card offers "Use a password instead". A typed password passes from the card to a Rust command once and is never stored or logged.

| Flow | Entry point | Email sent (template) | Result | Failure cases |
|---|---|---|---|---|
| Registration | sign-in card; optional "I am 18 or older" box ([PRIVACY.md](PRIVACY.md)) | `confirm-signup` (code + link); none with Google or Apple | account created, signed in | wrong or expired code; address already used (same neutral answer) |
| Sign-in, email | card: code or link; or "Use a password instead" | `magic-link` (link and code); none with a password | session | expired or used code; wrong password; rate limit; no hint whether an account exists |
| Sign-in, Google | card → system browser | none | session, or new account with the same optional 18+ box | cancelled, time-out, app closed (restart) |
| Sign-in, Apple | card → system browser (needs paid Apple membership) | none | as Google; email may be a relay address | as Google |
| Confirm 18+ (later) | Settings, or a locked AI feature | none | server stores "confirmed: yes" and date; Google-backed features unlock ([AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md) §2) | offline; the app never unlocks on its own flag |
| Take back 18+ (PROPOSED) | Settings | none | server deletes the confirmation and records that; Google-backed features lock again at once | offline; the change counts only once the server has it |
| Email verification | code or link from `confirm-signup` | `confirm-signup` | address confirmed | expired: resend; link opened on another device: use the code |
| Password recovery | "Forgot password?" | `password-reset` | new password set after the callback; code sign-in always works without it | expired or used link; other device |
| Change email | account settings | `email-change` | new address after confirmation | address in use; unconfirmed change keeps the old one |
| Link a second method | account settings, while signed in | none | Google or Apple added to this account; setting a password adds that method | identity already on another account: refuse, do not merge. Supabase also links matching emails automatically, and manual linking is beta |
| Sign-out | account settings | none | section 8 | unsynced changes: warn first |
| Account deletion | account settings, sign in again | `delete-account-confirm` (sent by our function) | server data deleted; this computer asks as below | offline; subscription cancel fails: stop and report |

**`account_deleted` on other devices** (error code in [SYNC_CONTRACT.md](SYNC_CONTRACT.md)): stop sync, sign out, delete tokens and cached entitlements, then ask "Keep a local copy" (default) or "Remove from this device". Never wipe without asking.

Automatic linking must only join **verified** addresses; confirm the exact Supabase rules and test a pre-registered unverified address at M3. Source: [identity linking](https://supabase.com/docs/guides/auth/auth-identity-linking), 2026-12-29.

## 10. Encryption at rest

| Option | Pro | Con / recovery |
|---|---|---|
| **A. None, rely on OS disk encryption (recommended v1)** | simple; data survives reinstall via backups | readable by other programs of the same user; many Windows Home PCs may have disk encryption off |
| B. SQLCipher, random key in keychain | protects a copied file | OS reinstall or profile loss destroys database **and** backups; needs recovery key; extra build work for three targets; does not stop same-user malware |
| C. SQLCipher with user password | portable | forgotten password = lost schoolwork |
| D. Password option for exported backups only | protects files sent or stored elsewhere | forgotten password loses that backup; can be added later |

Recommendation: A for database, attachments and automatic backups; tell users to turn on BitLocker/device encryption or FileVault; consider D later. Server data is protected by TLS, provider disk encryption and RLS; it is **not** end-to-end encrypted, and the privacy notice must not suggest it is. Owner decision if B or C is wanted: before the M0 storage format is frozen is cheapest.

## 11. Updates

Tauri updater signatures are mandatory and checked against a public key in the app. The private key stays offline with a backup and in the protected release environment; **losing it strands installed users, leaking it lets an attacker ship updates.** Full specification: [UPDATES.md](UPDATES.md). In addition (PROPOSED there): a **spare key** that never goes online, its public half already in the app; signatures bound to the version (`requireSignedVersion`); a **signed manifest** with its own key, channel and rising sequence, because every build ever signed stays validly signed; signing in a separate, approved job that runs no build code; no updater or process permission for any window, only the app commands of UPDATES §5.6, none of which takes an address, path, version or key; recovery before the web view when a version cannot start; local data is never locked. What stays unprotected (withheld news, the owner's GitHub account, a hostile build dependency) is listed in UPDATES §4.2. Separate stable and beta manifests; no downgrade; flush and back up the database before installing; an app meeting a newer schema opens read-only. OS code signing is separate ([RELEASE_TEST_MATRIX.md](RELEASE_TEST_MATRIX.md)).

### 11.1 Speech runtime and voice downloads

Per [READ_ALOUD.md](READ_ALOUD.md) (PROPOSED). The two speech engines (`libpiper` with eSpeak NG and its data, and `sherpa-onnx`) are built into the app and updated only by the signed updater. The voices of a language pack are downloaded on request over HTTPS (also after a redirect) from the project's GitHub Release assets (fallback: Hugging Face), each file checked against a SHA-256 pinned in the app **before** it is loaded, and deleted on mismatch; the hash is compared again each time a voice is loaded, so native code never loads an unpinned file. A download stops as soon as it is larger than the pinned size, with a fixed cap per file and per pack. A pack is a list of plain files: no archive is unpacked, and local names come only from the list in the app. Files live in the app's local data folder (`voices/<component>/<version>/`), are not synced or backed up, and can be removed in Settings. Read-aloud text never leaves the device.

## 12. Server side (summary)

RLS on every table with owner checks on read and write; private Storage buckets with per-user policies; private Realtime channels; Edge Functions verify the user token and rate-limit (one exception: `account-status` answers without a session and returns only whether an account still exists, which other devices need after an account deletion; it is rate-limited and reveals nothing else); Stripe and store notifications verified by signature and processed once. AI provider keys and the page-signing key exist only here ([../SECRETS_MAP.md](../SECRETS_MAP.md)); each provider has an on/off switch, and the age gate is checked before anything is reserved or sent. Account deletion runs server-side (issued tokens stay valid until expiry: keep lifetime short).

## 13. Threats and tests

| Threat | Test | Milestone |
|---|---|---|
| WebView reaches forbidden commands or files | call every command from every window; built-app CSP check blocks inline and remote script | M0 |
| Corrupt or interrupted database write | kill during save; `quick_check`; restore | M0 |
| Secrets committed or logged | gitleaks hook and CI (exists); seeded-secret log scan | M0 onward |
| Script injection through paste or note content | hostile HTML, SVG, `javascript:` fixtures | M1 |
| Unsafe links and attachments | bad schemes, UNC, double extension, bidirectional names; each type of §5.1 asks, `.py` among them; `.docm`, `.html`, `.svg`, `.java` and an unknown type do not; the second opening of the same file does not; a name and content that disagree; an ID of another account; the stored file is unchanged after a program saved the working copy | M1 |
| Malformed Markdown, attachments, documents | fuzz and limit tests; nothing partially written | M1 |
| Malformed backup, `.ics`, share code | mobile golden files as valid input, mutated copies as invalid | M2 |
| Reminders leak another profile's titles | switch profile, inspect scheduled notifications | M2–M3 |
| Cross-account access | two users **and** anonymous against every table, bucket, channel and function: read, insert, update, delete, forged owner ID | M3 |
| Stale local cache after switch or sign-out | marker data of A never appears for B (UI, search, disk after removal) | M3 |
| Forged, duplicate, expired callbacks | each row of section 9 | M3 |
| Forged entitlement or quota | edit local cache, fake deep link, replay webhook, parallel AI requests | M3 |
| Altered or truncated voice download | wrong hash and cut download rejected, nothing loaded | M2 |
| Hostile AI page escapes the frame or reaches the network | [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md) §5.5 tests 1–6 and 9–10, with a page that skips the parser, on the built app per platform | M3 |
| Parser bypass, unsigned or altered page, re-check abuse, key rotation | §5.5 tests 7–8; after a rotation old pages still show; withdrawn-key pages do not | M3 |
| Age gate or provider switch bypassed | unconfirmed account calls the server directly; edited local flag; switched-off provider: refused, nothing sent or charged | M3 |
| Tampered or interrupted update; old, withdrawn or beta build offered; lost/rotated key; version that crashes at start | [UPDATES.md](UPDATES.md) §8, tests 1–13: rejected; old or new version starts, or the recovery dialog installs a repaired one; data intact | with the updater (pulled forward from M4) |
| Dependency vulnerabilities and licences | `cargo audit`/`cargo deny`, `pnpm audit` in CI (PLANNED) | M0 onward |

## Sources (accessed 2026-12-29)

[Capabilities](https://v2.tauri.app/security/capabilities/) · [CSP](https://v2.tauri.app/security/csp/) · [deep linking](https://v2.tauri.app/plugin/deep-linking/) · [updater](https://v2.tauri.app/plugin/updater/) · [opener](https://v2.tauri.app/plugin/opener/) · [keyring](https://docs.rs/keyring/latest/keyring/) · [Windows backend](https://docs.rs/crate/keyring/latest/source/src/windows.rs) · [PKCE](https://supabase.com/docs/guides/auth/sessions/pkce-flow) · [email OTP](https://supabase.com/docs/guides/auth/auth-email-passwordless) · [user deletion](https://supabase.com/docs/guides/auth/managing-user-data)
