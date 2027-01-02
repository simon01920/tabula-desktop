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
- All networking and auth run in Rust ([../ARCHITECTURE.md](../ARCHITECTURE.md)): the app's own page never talks to Supabase or any network host (embedded websites do, in frames of their own: section 4.2), and tokens never enter it, so injected script cannot read the session.
- Keychain unavailable or denied: stay signed out with a clear message; never fall back to plain storage.

**School sessions** come in a later step of [SCHOOL_SYNC.md](SCHOOL_SYNC.md) §4; its security table is written before the first request exists. Until then the app holds no secret of a school.

## 3. Tauri capabilities per window (PROPOSED)

All app commands are callable from every window unless listed in `AppManifest::commands`, so list them there and write one capability file per window label. No `remote` entries. Only Rust or `main` creates windows.

| Window | Allowed app commands | Plugins / core permissions |
|---|---|---|
| `main` (planner, notes, settings, sign-in) | planner, notes, search, attachment-by-ID, import/export (Rust shows the file dialog), auth, sync, billing open, AI request, read-aloud and voice download/remove, support report | window-state, opener (https, mailto only), deep-link events; updates only through app commands ([UPDATES.md](UPDATES.md) §5.6) |
| `note-*` (extra note windows, if adopted) | read/write the opened page, its attachments, search; create a linked task (`/homework`: one Rust command inserts the task row and the note operation in one transaction) | window controls, opener (same limits) |
| `quick-add` (hotkey) | list subjects and next lessons; create tasks only (v1) | hide/close own window |
| `tray` (next lesson popover; optional, M2) | read today's lessons, "open in main" | none |
| print and PDF (built 2027-01-02) | no window of its own: `main` prints itself | `print_page`, `page_pdf` |
| AI page frame (an `iframe` inside the note's page area, served by `tabula-page:`; not a window) | **none** | none; no capability for its origin, no network |
| Embedded website (an `iframe` in a note; not a window) | **none** | none; no capability names a remote address |

Tray: M0 is a native menu and tooltip (no window, no capability file); the popover is M2 and optional. The icon is on by default with a Settings switch.

Not given to any window: fs, shell, sql, http plugins; `open-path`; arbitrary process start. Global shortcut and autostart are off until the user enables them in Settings, and are set from Rust.

## 4. Content Security Policy (PROPOSED)

```
default-src 'self'; script-src 'self'; style-src 'self';
img-src 'self' tabula-file: http://tabula-file.localhost data: blob:; font-src 'self';
media-src 'self' tabula-file: http://tabula-file.localhost; connect-src ipc: http://ipc.localhost;
object-src 'none'; frame-src https: tabula-page: http://tabula-page.localhost; frame-ancestors 'none';
base-uri 'none'; form-action 'none'
```

Tauri enforces CSP only when configured. No remote scripts, fonts or images (a remote image in a pasted note would leak the reader's IP). Tiptap and KaTeX may inject styles that break only in the **built** app: test there, and loosen `style-src` only, if needed. No devtools in release builds. Test sound and video through `tabula-file:` in the built app.

**In `tauri.conf.json` today** (2027-01-01): `img-src` and `media-src` as above, since the embeds `frame-src https:` and `frame-ancestors 'none'`, in `csp` and `devCsp` alike. To come with the AI pages (M3): the two `tabula-page` sources.

**The visual formula field runs under this policy unchanged** (MathLive 0.112.1, tried in the built app 2027-01-02). MathLive puts its markup together as text with `style="…"` attributes; `style-src 'self'` refuses every one (`style-src-attr`: 7 refusals for an empty field, 42 once the quadratic formula is in it), and the formula collapses. It refuses nothing else of it: its style sheets are constructed (`adoptedStyleSheets`), it adds no `<style>` element, no script and no `eval`, and with fonts and sounds off it asks the network for nothing. So no exception is made. Its hook `MathfieldElement.createHTML` gives the attribute another name, and `formula-visual.ts` sets the value through `element.style`, which the policy allows and KaTeX does as well.

What this opens, and how it is closed (review F1, 2027-01-02). `\htmlData{style=…}` lets a formula write `data-` attributes, and so could have chosen the value that we set. Now: (1) before the renaming, every `data-` attribute except MathLive's own `data-atom-id`, every `href` and every `id` is removed, and the name that we use is random at each start; (2) at a paste, after a redo and when a formula is opened, the commands that MathLive **understood** are checked, not the typed text, so `\csname htmlData\endcsname` and `^^5chtmlData` count as `\htmlData`: `\html…`, `\class`, `\cssId`, `\style`, `\href`, `\url` and `\includegraphics` are refused before anything is drawn (a paste is first read by a field of its own, which is thrown away), and the student is told. Of the clipboard only LaTeX and plain text are read, never MathLive's own JSON; (3) the field has `contain: layout paint` and a largest height, so nothing in a formula is drawn outside it.

What still reaches a style: MathLive's own layout values, and sizes and colours that a formula states with ordinary commands (`\rule`, `\hspace`, `\textcolor`, `\bbox`, `\enclose`), which MathLive checks against a list. MathLive listens for window messages for its on-screen keyboard (off) and accepts only the app's own origin, so a framed website is not heard. The version is pinned; the render check `formula` fails on any refusal by the policy.

**`tabula-file:` instead of `asset:`.** Tauri's `asset:` takes a full path, which the page must never see ([SYNC_CONTRACT.md](SYNC_CONTRACT.md) §11), and guesses the type from content or name; our files are named by hash, so an SVG gets the wrong type (read in tauri 2.13.1). Our own protocol takes an **attachment ID**: Rust looks it up in the current account and answers only for pictures, sound and video, with the type from Rust's look at the first bytes, not from the name, byte ranges, `X-Content-Type-Options: nosniff` and `Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; sandbox`. The last header matters: Tauri counts a page of any registered protocol as local, so nothing served there may ever run as a page. The answer has no `Access-Control-Allow-Origin`: a framed site that knows an ID can neither read the file nor its pixels. Tauri's `asset:` sends that header, so its code is not copied. HTML, AI pages and every other kind: refused, also as a download: what the page cannot show, it only opens, shows in its folder or saves through Rust.

**Print and PDF** (EDITOR §6) make no window, no address and no exception to the policy. The note's HTML export is parsed without running anything and put into the app's page, where the policy above holds for it: nothing is loaded from elsewhere, pictures are `data:` addresses that Rust gave for this page. Styles come from code (constructed style sheets), never from markup. The page can ask Rust for two things only, with three numbers that Rust checks: open the system's print dialog, or give the PDF of itself. It gets bytes, no path; where they are saved is asked by `export_file`. `unsafe` calls into WebView2 and WebKit are in `crates/tabula-print` alone, those for the right-click menu (section 4.2) too.

### 4.1 AI-written pages

Model-written HTML and CSS may be displayed **only** inside the locked frame. The model writes no script; the only script is Tabula's fixed, hashed runtime. Detail (allow-list, headers, channels, tests): [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md) §5.

| Control | Summary |
|---|---|
| Allow-list parser | one versioned list; rebuild from the parsed tree, on the server and again in the app; model bytes are never stored or shown |
| Signature | the server signs page and list version; the signature names its key (key ID, stored with each page); the app shows only a verified page, checked at every display (also after sync, backup restore or import) |
| Key rotation | the new public key ships in the app before the server signs with it; old public keys are kept so stored pages still verify. Steps: [../SECRETS_MAP.md](../SECRETS_MAP.md) |
| Leaked key | withdrawn in an app update: pages signed with it are not shown and are not re-checked |
| Re-check (other list version) | the server first verifies the present signature with a key that is not withdrawn, so nobody can get a foreign page signed; rate limited, same size limits |
| Locked frame | `sandbox="allow-scripts"`, own protocol with its own policy (`default-src 'none'`), no commands, no network; messages from the frame are ignored; Rust serves only signed, checked pages by ID. **Inside a second, empty page of the same protocol** whose policy allows frames only from `tabula-page:`: the app's own `frame-src` allows `https:` since embeds exist, so it no longer stops an AI page from navigating to a website (AI_STUDY_TOOLS §5.3) |
| Look-alikes and freezing | no inputs; border and label outside the frame; size and layout limits and a load timeout; a platform that fails the frame tests ships without pages |
| Outside the app | never opened by the operating system or served through `tabula-file:`; every export carries the policy |

The parser and the frame are independent: either alone should stop a hostile page.

### 4.2 Embedded websites

A note can show a website or an online video ([EDITOR.md](EDITOR.md) §2.4). The site runs its own script in its own frame. "Read" = read on 2026-12-31 in the pinned sources, tauri 2.13.1 and wry 0.58.2.

| Constraint | Rule |
|---|---|
| Address | `https:` only, checked when made, when shown and by `frame-src`. `http:` is raised to `https:`. Never `file:`, `data:`, `blob:`, `javascript:` or our own protocols |
| Frame | `sandbox="allow-scripts allow-same-origin allow-forms allow-popups allow-presentation"`; `allow="picture-in-picture; encrypted-media"`, and `fullscreen` in front of it **only for the known video sites** (EDITOR §2.4: YouTube, Vimeo): a website that may fill the window after one press could imitate the app and ask for a password; `referrerpolicy="strict-origin-when-cross-origin"`; `loading="lazy"`; `tabindex="-1"`. Not given: full screen to any other site, top navigation, downloads, modal dialogs, pointer lock, autoplay, camera, microphone, location, clipboard |
| `allow-same-origin` | leaves the site its **own** origin, which players need. It would be dangerous only for a page of the app's origin. That cannot appear: `http://tauri.localhost` and `tauri:` do not match `https:`, and `frame-ancestors 'none'` stops a framed site from nesting the app. **Therefore `useHttpsScheme` must stay `false`**: with it the app's address would be `https:` too |
| Commands | none. Tauri gives a remote address commands only through a capability with `remote.urls` ([Tauri, Remote API Access](https://v2.tauri.app/security/capabilities/#remote-api-access)); we have none, and never `dangerous…` settings. Every app command is in `AppManifest::commands`, so the permission check applies to all |
| What really protects on Windows | wry adds start-up scripts to **every** frame there, so a framed site sees `__TAURI_INTERNALS__` and the invoke key (read). The key is no protection then; the request's `Origin` header is, which the site cannot set: a remote origin has no permission and is refused (read). [GHSA-7gmj-67g7-phm9](https://github.com/advisories/GHSA-7gmj-67g7-phm9), which confused such origins, is fixed from 2.11.1: never go below |
| One command is exempt from that check | Tauri's own fetch of `Channel` data (read). So **no command of ours uses `tauri::ipc::Channel`** (none does today) |
| Tauri's own use of that store | when `ipc.localhost` cannot be reached, Tauri 2.13.1 falls back to messages. It does **not** put large answers into the store then: the page's script marks each such call `customProtocolIpcBlocked`, and Rust then hands the answer straight to the app's page (read: `scripts/ipc-protocol.js`; `can_use_channel_for_response` in `src/ipc/protocol.rs`). So nothing of ours lies there for a frame to fetch. Because this rests on Tauri's inside, a test holds it, run again with every Tauri update: §13. A fallback lasts until the page is loaded again and is written only to the web view's own console. So nothing we do may cause one: the page is told of a wanted window only after WebView2 has its answer. Told from inside the handler, the page's next command went out as plain HTTP to port 80 of this computer, with the invoke key (seen 2027-01-01). Two more guards, because a command that happens to run in the few milliseconds of a window request is missed too, and a site can ask for windows all the time: the web view is started with `--host-resolver-rules="MAP *.localhost ~NOTFOUND"`, so that no such name ever leads to a program on this computer, and `lib/channel.ts` sends a failed command again, up to six times within 3.8 s, so that Tauri does not fall back |
| A command is done once | a request that fails may have been carried out, with only its answer lost: about half of them, in such a flood. So every call of `lib/commands.ts` carries a random ID in the header `Tabula-Call`, which stays the same when `lib/channel.ts` or Tauri's own fallback sends it again. Rust runs a known ID never again: it gives the first answer, an error too, and a repeat that comes meanwhile waits for it (`src-tauri/src/once.rs`). The macro that declares the commands takes each of them through this, so none can be left out. Kept in memory only: the last 10,000 IDs (at 500 calls in a second, 1,900 finish in 3.8 s) and at most 8 MB of answers, or the newest one if it is longer. A repeat whose answer was dropped is refused, not run. Calls that still run are never forgotten. A website gets nothing by an ID: it is refused before the handler. Not covered: Tauri's own window and event commands, which touch no data |
| Messages | the app has no `message` listener that acts on a frame |
| Top window | cannot be navigated: no `allow-top-navigation`. In addition a navigation handler (`may_go` in `embed.rs`). Windows reports only the top level there: allow the app's own address and nothing else. macOS reports frames through the same handler without saying so: allow the app's address, `https:`, `about:blank` and our protocols; the sandbox is then the protection |
| New windows | a new-window handler always answers "deny" and hands an `https:` address to the system browser, under the rule below. Without a handler wry opens nothing, and links in a framed site would be dead |
| When a new window is allowed | wry does not say whether the student clicked, and clicks inside a frame are invisible to the app. What the app does see is the **entry**: the frame gets the focus while the pointer has come onto it, or by Enter. One entry allows **one** window. After it the app takes the focus back to the block; a new entry needs the pointer to leave the frame and come back, or Enter. Everything else is held back and offered in the bar (EDITOR §2.4). Rust's handler always denies and passes the address to the app's page, which counts entries and calls the ordinary "open link" command; that checks `https:` again. Limit, stated: a page may use up the one window before the student clicks its link. A true "one per click" exists on Windows only (WebView2 marks requests started by the user) and needs native code that wry does not offer **Worst case, stated once:** a hostile page can open one browser tab each time the pointer passes onto its frame, never one by itself and never in a row. **Built better than that on Windows (2027-01-01):** WebView2 reports a mouse press or key inside a frame in the app's own `navigator.userActivation`, and a window that opens uses it up. The app looks ten times a second and lets one window through for each press, at most 1 s after it was last reported; coming onto the frame alone allows none. On macOS, where nobody has tried it, the rule "one for each entry" holds. |
| Local network | not framed and not asked, compared without a dot at the end: `localhost` and every name under `.localhost`, names without a dot, `.local`, `.internal`, `.home.arpa`, and addresses that are loopback, private, link-local, shared (100.64/10), unique local, unspecified or multicast, in any spelling the URL parser accepts and also as IPv4 inside IPv6. Reason: a note can come from somebody else and a frame loads without a click, so opening a note must not reach the student's router. Such an address stays a card that opens in the browser. Known limit: a public name that **leads** to a local address is caught in Rust's request, not in the frame |
| Rust's request (`embed_check`) | one command, one address, only when the student makes, retries or refreshes an embed. Rules, also for User-Agent, certificates, size and character set: EDITOR §2.4. Names are resolved by us, each address is checked, and the connection goes to the checked address, again after every redirect; with a system proxy only the name and literal addresses can be checked. Answers with normal address, view, title and reason, never with content or headers. Address and title are not logged |
| Right click | a right click in a frame never reaches the app's page, so Rust filters the web view's own menu (Windows, `filter_menus` in `crates/tabula-print`, since 2027-01-02). In a frame nothing opens: no Back, Reload, Save as, Print, Share or Inspect. Only on selected words **Copy** stays: it is the student's own act, and the site gains nothing that Ctrl+C in it does not already give. In a field for words of the app's own page the edit commands stay: undo, cut, copy, paste, paste as plain text, select all (redo is let through too, but WebView2 never shows it, even unfiltered). Its spelling rows, named `spellcheck`, go: a suggestion cannot be told from "Add to dictionary", and the app has its own spell-check; so the web view's check is off in every field (`spellcheck="false"` on `body`). A row whose name is not known goes. In a frame whose address has no origin (`about:`, `data:`) nothing opens, Copy neither. After an error while filtering nothing opens. **If the filter cannot be set at all**, WebView2's own menus are switched off altogether and one line goes to the log: the student then has no edit menu in fields and no Copy by right click in a website; Ctrl+C, X, V, Z and A still work. Only if that fails as well, or the web view cannot be reached, does the unfiltered menu stay, and the log says so. The frame is told by its address (a website's frame can carry the app's, but `frame-ancestors 'none'` leaves only an error page without a field in it), not by `IsRequestedForMainFrame`, which says false for the app's own page too (seen). macOS has no such event: what a frame shows there is **not verified and open** (KI-56) |
| Site data | cookies and storage of framed sites are in the WebView's folder of the profile and go when that is cleared (section 8) |

**Does `frame-src https:` weaken the app's own policy?** Not for script: `script-src 'self'` is unchanged, a framed page is a separate document under its own policy, and nothing of it runs in the app. One thing does change: script that already ran **inside the app** could now send data out through the address of a frame, where before the policy left it no way. What keeps script out is as before `script-src 'self'` and the paste rules of section 6.

## 5. Filesystem, links, attachments

| Topic | Rule (PROPOSED) |
|---|---|
| Storage | database, attachments and backups in the local app-data folder, never a cloud-synced or network folder; per-account subfolders (section 8) |
| Scope | WebView has no filesystem permission and no path; `tabula-file:` (section 4) serves pictures, sound and video of the current account by attachment ID, never an AI page |
| Attachment names | files are named by their SHA-256; the original name is display text only (no path separators, control or bidirectional override characters) |
| Import/export paths | chosen in a native dialog opened by Rust; the WebView never passes a path |
| Links in notes | allow `https`, `mailto`; validate in Rust; reject `file:`, `javascript:`, `data:`, custom schemes and UNC paths; show the real destination before opening from imported or synced content |
| Opening attachments | **every file opens in its default program** (owner, 2026-12-30), also macro documents, web pages, source files and unknown types. **The app asks only before running programs, scripts and shortcuts**, once per file and device: "*setup.exe* is a program. Open it?" with the buttons **Cancel**, **Show in folder** and **Open**. **Rust asks, in a dialog of the system**, because a script in the page could answer one of ours. **The safe answer is the default:** Cancel has the focus, so Enter or Space pressed while the question appears, and Esc, never open the file. Open must be reached with Tab first. Cancel and Show in folder do not count as the answer: the next opening asks again. "File" means the exact content: after a change the app asks again. List: §5.1 |
| How a file is opened | the WebView gets no file permission and no opener command for files. It calls our own command with an attachment ID; Rust finds the record in the current account, reads type from name **and** content (if they disagree, the stricter one decides whether to ask) and opens a **working copy** with the real name in a private folder, never the stored file: a program saving into it would break the hash |
| Working copies | a changed one is offered as "Keep the new version" (DATA_MODEL §3.1) and never deleted unasked; before a page is deleted for good, the app names its changed files and asks, and the automatic clean-up of the trash keeps such a page; unchanged ones go at the next start; removing the account's data and switching accounts clear all, after asking about unsaved changes |
| "From the internet" mark | kept as `webMark` on the record; working copies and saved copies get the system's mark if the original had it or the file came by sync, so Office opens them protected. Dropped and pasted files count as from the internet, because the web view does not say where they come from. A saved copy does without the mark on a disk that cannot keep it (FAT, exFAT); a working copy does not |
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

Paste goes through the editor schema: only known nodes, marks and attributes survive. Strip scripts, event handlers, styles outside the allowed formatting, iframes, forms, SVG and remote images (import pasted image bytes as local attachments instead). A pasted `iframe` never becomes an embed: that is made only from an address, by the student's own choice. Links follow section 5. Word, Excel and web HTML are tested with fixtures. Copy puts plain text and sanitised HTML only, no internal IDs or account data.

## 7. Untrusted imports

Common rules: parse in Rust; cap size, counts and nesting; validate everything before writing; preview; apply in one transaction after a pre-import backup; a failed or cancelled import changes nothing; errors never echo content into logs.

| Source | Specific checks |
|---|---|
| Backup (`.tabulabackup`) | magic line, format and schema version (newer: refuse), declared byte count and SHA-256 (detects damage, **not** authenticity), 64 MB cap as on mobile, ID and reference validation; "replace" needs explicit confirmation |
| `.ics` (built 2027-01-02, `tabula-core/src/ics`) | 5 MB (one byte more is not read on), 200,000 lines, 8 nested components; 1,000,000 computed dates and 20,000 lessons on their dates, which ends every endless rule; only one year before today to two years after; 200 subjects, 2,000 lessons, 200 breaks and 1,000 exams in one timetable; names of 100 characters without control and direction characters. Over a bound or cut off: an error, never half a timetable. Addresses, attachments, attendees and descriptions are not read, nothing is fetched. A zone is looked up by name in the app's own data, never as a path. Tests: the damaged files of the phones, random files, each bound, 4 MB in every property |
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

### 11.2 Spell-check worker and dictionary packs (built 2027-01-01)

Per [EDITOR.md](EDITOR.md) §2.2. The dictionaries are data from others, and the checker written for them is known to hang and to crash, so both run in a **process of its own**: this program started with `--spell-worker`, before Tauri, the store and the single-instance check. On Windows a job object caps its memory (300 MB), forbids further processes and ends it with the app; every answer has a limit in processor time. It gets words and dictionaries through its input and by its code opens no file and no connection, but it runs with the student's full rights: that is a property of the code, **not a barrier of the system**. Words are never logged or stored. macOS has neither the memory cap nor the processor-time limit yet.

Packs: only `spell_install` downloads, through the updater's transport (HTTPS only, also after a redirect). A debug build alone can be pointed at `http://127.0.0.1` for the checks (`TABULA_DICTIONARY_SITE`, [DEVELOPMENT](../DEVELOPMENT.md)); that code is not in a build for users. The catalogue with the hash of each manifest is compiled into the app; the manifest names each file with size and hash. No archive is unpacked, a file ends at one byte too many, and names are plain names with the endings `aff`, `dic`, `md` or `txt`. At each loading the manifest is compared with the catalogue again, and the files with the manifest. A pack older than the one the app knows has only its own manifest: **another program of the same user could exchange both**; it would reach the worker, not the app.

## 12. Server side (summary)

RLS on every table with owner checks on read and write; private Storage buckets with per-user policies; private Realtime channels; Edge Functions verify the user token and rate-limit (one exception: `account-status` answers without a session and returns only whether an account still exists, which other devices need after an account deletion; it is rate-limited and reveals nothing else); Stripe and store notifications verified by signature and processed once. AI provider keys and the page-signing key exist only here ([../SECRETS_MAP.md](../SECRETS_MAP.md)); each provider has an on/off switch, and the age gate is checked before anything is reserved or sent. Account deletion runs server-side (issued tokens stay valid until expiry: keep lifetime short).

## 13. Threats and tests

| Threat | Test | Milestone |
|---|---|---|
| WebView reaches forbidden commands or files | call every command from every window; built-app CSP check blocks inline and remote script | M0 |
| Corrupt or interrupted database write | kill during save; `quick_check`; restore | M0 |
| Secrets committed or logged | gitleaks hook and CI (exists); seeded-secret log scan | M0 onward |
| Script injection through paste or note content | hostile HTML, SVG, `javascript:` fixtures | M1 |
| Unsafe links and attachments | bad schemes, UNC, double extension, bidirectional names; each type of §5.1 asks, `.py` among them; `.docm`, `.html`, `.svg`, `.java` and an unknown type do not; the second opening of the same file does not; Enter, Space and Esc pressed at once in the question never open it, and after Cancel or Show in folder it is asked again; a name and content that disagree; an ID of another account; the stored file is unchanged after a program saved the working copy | M1 |
| Embedded website reaches the app, the top window or the local network | built app, each platform, a hostile test site in a frame: call every command, on Windows with the invoke key found in the frame; `postMessage`; navigate `top`; `window.open` of `https:`, `file:`, `tabula:` in a loop, without a click, with the pointer resting on the frame, and twice after one entry; download; with `ipc.localhost` blocked in the app's page and an answer above 8 KB on its way, fetch `Channel` data with the key under every number from 0 to 1,000: nothing found; on macOS messages from `about:blank`, `srcdoc`, `blob:` and `data:` frames: the app does not end; nest `http://tauri.localhost`, `http://tabula-file.localhost/<known ID>` and an AI page; redirect to `http:` and to our addresses. `embed_check` with `https://x.localhost`, `https://localhost.`, `https://127.0.0.1`, `https://2130706433`, `https://[::ffff:10.0.0.1]`, a name that resolves to a private address, a redirect there, an endless body: refused or cut, nothing local contacted | M1 |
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

[Capabilities](https://v2.tauri.app/security/capabilities/) · [CSP](https://v2.tauri.app/security/csp/) · [frame-ancestors](https://www.w3.org/TR/CSP3/#directive-frame-ancestors) (2026-12-31) · [frames and commands, GHSA-57fm-592m-34r7](https://github.com/advisories/GHSA-57fm-592m-34r7) (2026-12-31) · [deep linking](https://v2.tauri.app/plugin/deep-linking/) · [updater](https://v2.tauri.app/plugin/updater/) · [opener](https://v2.tauri.app/plugin/opener/) · [keyring](https://docs.rs/keyring/latest/keyring/) · [Windows backend](https://docs.rs/crate/keyring/latest/source/src/windows.rs) · [PKCE](https://supabase.com/docs/guides/auth/sessions/pkce-flow) · [email OTP](https://supabase.com/docs/guides/auth/auth-email-passwordless) · [user deletion](https://supabase.com/docs/guides/auth/managing-user-data)
