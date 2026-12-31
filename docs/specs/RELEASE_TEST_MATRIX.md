# Release test matrix

Status: P1 proposal. **Nothing is built or measured.** Related: [SECURITY.md](SECURITY.md), [../TESTING.md](../TESTING.md), [../DEVELOPMENT.md](../DEVELOPMENT.md), [../PLAN.md](../PLAN.md). Platform facts and prices are from web sources read 2026-12-29; check prices again before buying.

## 1. Result labels

| Label | Meaning |
|---|---|
| PHYSICAL | measured or checked on real reference hardware; the only kind that passes a performance target |
| VIRTUAL | VM, cloud Mac or x64-on-ARM emulation; function evidence, not performance |
| CI | hosted runner; regression trend and smoke only |
| UNMEASURED | not done; never counted as a pass |

A result is **pass**, **miss** or **not measured**, with app commit, OS build, WebView version, hardware, date and raw numbers.

## 2. Reference hardware and versions (PROPOSED)

| Platform | Reference | Availability |
|---|---|---|
| Windows x64 (low end) | Intel N100 or i3-1115G4, 8 GB, SSD, 1080p, Windows 11 Home | UNKNOWN; the development PC is not a low-end reference |
| Windows ARM64 | entry Snapdragon X laptop, 16 GB | UNKNOWN (question 1) |
| macOS ARM64 | MacBook Air M1, 8 GB | **not available** |

| Version | Proposal |
|---|---|
| Windows | Windows 11; oldest tested 24H2 (build 26100); verify Microsoft servicing dates at M4 |
| WebView2 | Evergreen (part of Windows 11); record the version per run; keep the default download bootstrapper |
| macOS minimum | 14.0, set in `bundle.macOS.minimumSystemVersion`. Caution: with macOS 27 current, 14 may no longer receive Apple security updates (not verified); 15 is the alternative (question 3) |
| WKWebView | tied to the macOS version; test the minimum and the current release |

**Release build for measurements:** `tauri build` production bundle installed normally, Rust release profile (optimised, LTO, symbols stripped), Vite production build, no devtools, no WebDriver plugin, signed state noted. Antivirus default on, power plugged in, balanced power mode.

**Representative data (synthetic, generated from a fixed seed, PROPOSED):**

| Set | Content |
|---|---|
| Typical | 3 school years, 14 subjects, 35 lessons a week with A/B weeks, 600 tasks, 60 exams, 2,000 pages, 3,000 flashcards, 500 MB attachments, Slovak and English text |
| Stress document | one page of 10,000 blocks: headings, lists, to-dos, 20 tables (one 200×8), 100 images, math, code |
| Search corpus | 10,000 pages, about 2 million words, with diacritics |

## 3. Performance targets (locked by the brief)

| Target | Measured from → to | Runs | Deciding statistic |
|---|---|---|---|
| Cold start < 2 s | process start (timestamp in Rust) → first real data rendered and input accepted. Typical set | 10, each the first launch after reboot | p95, which with 10 runs is the worst run; median also reported |
| Idle RAM < 250 MB | 60 s after launch on Today, typical set, one window. Windows: private working set of the app **plus all its `msedgewebview2.exe` processes**. macOS: `footprint` of app plus its WebContent, GPU and Networking processes | 5 | worst; also report after 30 min of use |
| Keystroke-to-paint < 16 ms | `keydown` event time → frame containing the change is painted (Event Timing / double animation-frame marks plus WebView trace); screen scan-out excluded; spot-check with a high-frame-rate camera | ≥1,000 keystrokes per scenario: plain paragraph, inside large table, Slovak input composition | p95; report median and worst |
| 10,000-block document usable | stress document: open < 2 s; keystroke target above; scroll without frames over 50 ms; select-all, undo, search-in-page < 200 ms; save survives forced close (thresholds PROPOSED) | 5 | worst for open and commands, p95 for typing and frames |
| Search < 50 ms | query issued → ranked results rendered; also report the database time alone. Search corpus, warm cache | 200 mixed queries (short prefix, accented, no accent, no hit) | p95; report worst and first-query-after-start |

Read-aloud: idle RAM is measured with no voice loaded. In a test process the peak was about 400–610 MB ([READ_ALOUD.md](READ_ALOUD.md) §3.3), to be re-measured in the app for both engines; one engine loads only while reading and is released afterwards, so also report memory while reading and after release.

Risk: background research expects the RAM (WebView2 is multi-process), 16 ms (one 60 Hz frame is 16.7 ms) and search targets to be hard. That is an expectation, not a measurement. The targets stay; a miss is reported and the owner decides. CI runners only compare commits with each other.

## 4. Platform matrix

P = manual on physical machine, A = automated in CI, **G = verification gap**. Where no physical machine exists, A is partial evidence and the G stays open.

| Check | Windows x64 | Windows ARM64 | macOS ARM64 |
|---|---|---|---|
| Install | P clean user or VM; A silent install | A silent install on `windows-11-arm`; **G** | A mount DMG, copy; **G** Gatekeeper |
| First launch | P; A smoke | A smoke; **G** | A smoke; **G** |
| Tray / menu bar icon (M0 native menu and tooltip; popover M2, optional; on by default) | P menu, tooltip, next lesson, Settings switch off and on | **G** | **G** |
| Native menus, shortcuts | P | **G** | **G** (copy/paste depend on the menu) |
| Sleep / wake, date change | P sleep over midnight and a reminder | **G** | **G** |
| Close vs quit | P close hides, quit exits; A process check | A; **G** tray behaviour | A process check; **G** |
| Denied permissions | P turn notifications off; keychain failure injected in tests | **G** | **G** notification and keychain prompts |
| Reminders with app closed | P quit, sleep, powered-off cases | **G** | **G** |
| Upgrade from previous version | P signed test update; A schema migration tests | A install over old; **G** | A migration tests; **G** |
| Locked AI-page frame (§6.1) | P + A | **G** unless a device; A | **G**; A partial |
| Embedded websites, sound and video files ([EDITOR](EDITOR.md) §2.4, §2.5; hostile site: [SECURITY](SECURITY.md) §13): a YouTube and a Vimeo video play, a site opens in a frame, full screen, a card opens the browser, the keyboard gets out | P + A | A; **G** | A partial; **G**, above all YouTube |
| Read-aloud (§6.1) | P, both engines | **G** (both engines built in CI; if `libpiper` fails: Supertonic voices only, recorded) | **G** (both engines built in CI) |
| Ultra-only features: page, audio, infographic (§6.1) | P in staging | **G** | **G** |
| Performance targets | P on reference PC (UNMEASURED until obtained) | **UNMEASURED** | **UNMEASURED** |

Reminder expectation: OS-scheduled notifications should fire with the app quit (to be proven in a spike); Windows drops them if the PC stays off more than 5 minutes past due. The UI must not promise delivery while the machine is off and shows missed reminders on next launch.

**Closing the gaps:** borrow or buy a used M1 Mac, rent a cloud Mac (no real sleep or tray feel guaranteed), obtain an ARM device, or recruit named beta testers with a written checklist. A platform with open G cells may ship only labelled "beta, not verified on real hardware", with owner approval.

## 5. End-to-end testing per platform

| Layer | Windows x64 | Windows ARM64 | macOS |
|---|---|---|---|
| Renderer flows: Playwright (Chromium and WebKit) against Vite with mocked commands, plus axe | yes | same code | yes; Playwright WebKit is not WKWebView |
| Real-app smoke: WebdriverIO embedded driver (launch, create note, restart, persisted, search) in a **test build only** | A | A (support unconfirmed) | A (plain `tauri-driver` has no macOS support) |
| Built installer launch | A | A | A |
| Manual checklist | P | gap | gap |

## 6. Accessibility and language (benchmark WCAG 2.2 AA)

| Area | Check |
|---|---|
| Keyboard only | full walkthrough: Today → lesson → note → `/homework` → Tasks → back; slash menu, table edit, dialogs, no trap in the editor (Esc leaves Tab-indent); every drag has a keyboard or click alternative |
| Visual | visible focus, not hidden behind sticky bars; targets ≥24×24 px; contrast in light, dark and user subject colours; colour never the only cue; reduced motion; Windows high contrast; app zoom 200% |
| Screen readers | NVDA and Narrator each release (x64); VoiceOver **gap** (needs a Mac). axe covers only part |
| Windows scaling | 100, 125, 150, 200%, and each layout width down to the 480 × 360 minimum (breakpoints: [DESIGN_SYSTEM §6.2](../DESIGN_SYSTEM.md#62-the-size-table)); moving between monitors with different scaling |
| Long labels | pseudo-localisation (+40% length) and the longest real translations; no clipped controls |
| Plurals | Slovak and other Slavic forms (1, 2–4, 5+, decimals), per app language |
| Dates and time | locale formats, week start, 12/24 h, A/B weeks, DST, time zone change, school year rollover |
| Slovak text | ľ š č ť ž ý á í é ô ä in input, sorting, file names, exports, PDF |
| Search | "stastie" finds "šťastie" and reverse; highlight covers the right original characters |
| Character key shortcuts (WCAG 2.1.4, level A) | single-character shortcuts can be turned off, remapped, or work only while their component has focus |
| Shortcut collisions | every entry of the single table in [SHORTCUTS.md](SHORTCUTS.md) against OS, WebView, screen reader, editor and global shortcuts; Slovak, Czech and German layouts; AltGr on Windows; VoiceOver modifier (Control+Option) on macOS (**G**); global hotkey opt-in with conflict message |
| RTL readiness | no RTL language ships in v1 (all 12 mobile languages are left-to-right). Lint for logical CSS properties (`inline-start`, not `left`); run a mirrored pseudo-locale (`dir=rtl`); Arabic or Hebrew mixed with Latin text and numbers inside notes: caret, selection, lists, tables |
| Spellcheck | checks in §6.2; the app's own checker ([EDITOR §2.2](EDITOR.md#22-spellcheck-and-text-direction)), never in code blocks, inline code or formulas |

### 6.1 AI features and read-aloud

| Area | Check | Milestone |
|---|---|---|
| Locked frame | all of [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md) §5.5 on the built app, Windows x64 and ARM64 and macOS; a platform with an open channel or an unrun test does not get AI pages. Also: opens in the note's page area, light and dark, narrow window, keyboard can leave the frame | M3 |
| Age gate | sign up with and without the 18+ box (email, Google, Apple); locked message; confirm later; direct server call without confirmation refused; provider switched off uses the named fallback or "unavailable", not charged; on-device features unaffected. Non-Google behaviour follows the open choice 7 | M3 |
| Read-aloud language packs | Slovak, Czech, English, each: the size shown is what is still missing; download, cancel, resume after an app restart, hash check, wrong hash refused, file larger than stated stopped, redirect to plain HTTP refused, voice model terms shown before the Supertonic files, no connection, disk full; a second pack does not download the shared model again; removing one pack leaves the others working; uninstall removes all. The installer contains no voice. No button for a language that is not ready (Serbian, and the other app languages for now); never a system voice | M2 |
| Read-aloud voices | every voice of the line-up speaks on each target: Lili, Jirka, Cori, Supertonic female and male; a target without one engine offers the other's voices ([READ_ALOUD.md](READ_ALOUD.md) §5.2); the sentences of listening round 2 by ear per engine version | M2 |
| Read-aloud text expansion | all fixtures and property tests pass; each shipped language approved by a native speaker (English: a fluent reader); a note with every number form is read and no digit reaches an engine; the right sentence is marked; the note is unchanged ([READ_ALOUD.md](READ_ALOUD.md) §9, §10) | M2 |
| Read-aloud use | works with the network off after download; no network traffic carries note text; current-sentence highlight follows speech, scrolls, respects reduced motion; pause, stop (Esc), previous/next, speed; skips code blocks, says "formula" for a maths block; does not talk over a screen reader by default | M2 |
| Ultra-only | Free and Pro see AI quiz, summary, mind map, page, audio, infographic, lesson notes and the Smarter toggle marked "Ultra", nothing is sent, and a direct server call for any of them is refused; Pro can make a flashcard set, and it counts 1 of 5; Ultra: preview, generate, charge or release, offline replay; a request the allowance cannot cover is refused with the renewal date | M3 |

### 6.2 Spellcheck

Manual, on the built app, M1. The design and why the web view's checker is not used: [EDITOR §2.2](EDITOR.md#22-spellcheck-and-text-direction). Results use the labels of §1; a platform without a machine is **G**.

**Per language** (each row: download the pack; set the note to the language; type its fixture; wrong words marked, listed right words not; the intended word is suggested; add a word, restart, still accepted):

| Language | Windows x64 | Windows ARM64 | macOS ARM64 | Also check |
|---|---|---|---|---|
| sk | P | **G** | **G** | ľ š č ť ž ô ä ĺ ŕ; inflected forms; native speaker |
| cs | P | **G** | **G** | ř ě ů; inflected forms; native speaker |
| en | P | **G** | **G** | "colour" and "color" both accepted; typographic apostrophe |
| de | P | **G** | **G** | compounds, ß |
| fr | P | **G** | **G** | elisions (l’, d’), accents on capitals |
| hu | P | **G** | **G** | long compounds and suffix chains, load time |
| pl | P | **G** | **G** | inflected forms |
| ro | P | **G** | **G** | ș ț with comma, and the cedilla look-alikes |
| sr | P | **G** | **G** | Cyrillic |
| sr-Latn | P | **G** | **G** | č ć đ š ž |
| uk | P | **G** | **G** | until the licence is confirmed: "not available yet", no underlines; then apostrophe inside words |
| ja, zh-Hans | P | **G** | **G** | "not available" message; no underlines; IME composition undisturbed |

**Per platform** (once each):

| Check | Pass |
|---|---|
| Windows in English and in Slovak, with and without the Slovak language pack | identical results: the system makes no difference |
| macOS with automatic spelling and autocorrection on and off | no second underline, no system autocorrection changing text in the editor (`spellcheck="false"` is only a hint; an `autocorrect` attribute or native setting if needed) |
| No second checker | no web view underline in the editor or title, also after focus by keyboard or script |
| Two languages (sk + en) | both accepted; suggestions from both |
| Excluded text | nothing marked in code block, inline code, formula, address |
| 10,000-word note | time to first marks recorded |
| 1,000, 3,000 and 10,000 blocks, checking on and off | keystroke-to-paint p95 differs by at most 1 ms |
| Hostile text: paste the 96-letter Hungarian word and 100 similar strings | typing continues; app stays open; other words still marked |
| Kill the worker process | editor unaffected; checking returns |
| Hang that reaches the worker: a word of at most 40 letters that exceeds the time limit (found in the spike), or the test-only hang and stack-overflow commands | worker killed and restarted; typing unaffected; no error dialog |
| Dictionary load past its time or memory limit (test limit) | language shown as damaged; app unaffected |
| Worker start, app running (release and development build) | no window, no console flash, the main window does not come forward |
| App quit, app killed, and an update while the worker hangs | no worker process remains; the update installs |
| Source archives | each pack's source archive downloads from the same release |
| Suggestions | menu opens at once; suggestions follow or "No suggestions" within 3 s; closing the menu stops them |
| Pack: first note | one quiet offer with the size; nothing fetched before the click; dismissed, it stays away |
| Pack: download | progress, cancel, resume after restart, no connection, disk full, wrong hash refused, oversized file stopped, redirect to plain HTTP refused |
| Pack: offline, damaged, removed, renewed | ready pack works offline; no pack gives one quiet line; damaged file offered again; removal frees space; old pack works until the new one verifies |
| Licences | each pack and its Settings row show licence and source address |
| Network off, then a capture with it on | works offline with ready packs; no request except a started download |
| Off switch and "No spell-check" | all marks go; survives restart |
| Keyboard and screen reader | next misspelling, open menu, replace, add, return to the text; NVDA and Narrator (x64), VoiceOver **G** |
| Contrast, high contrast, 200 % zoom | underline visible in light and dark |
| Installer | holds no dictionary |

## 7. Environments

| | Development | Staging | Production |
|---|---|---|---|
| Supabase | local or dev project | separate project | separate project, EU region |
| Storage | dev buckets | staging buckets | private production buckets |
| Stripe | test mode | test mode, separate webhook secret | live mode |
| Store verification | sandbox | sandbox | production |
| AI (each provider: own key and switch) | stub by default; test keys with spend cap | real providers, low caps | production keys, caps and alerts |
| Email | captured locally or built-in (team only) | custom SMTP, team recipients | custom SMTP |
| App identity | separate bundle ID and data folder | separate | release ID |
| Data | synthetic only | synthetic only | real |

Secrets per environment: [../SECRETS_MAP.md](../SECRETS_MAP.md). Note: Supabase's free plan allows two active projects and pauses idle ones; a third environment may need the paid plan or a local dev stack.

## 8. Distribution

| Item | Now | Verified release artefact needs |
|---|---|---|
| Windows installer (NSIS primary; native ARM64 app, installer stub runs emulated) | unsigned placeholder | Authenticode certificate, `signtool verify`, install test |
| macOS DMG | ad-hoc placeholder, users must allow it manually; not fit for release | Apple Developer ID, notarisation and stapling, `spctl` check |
| Updater signature (Tauri) | own key, free; not OS signing | main, manifest and spare key generated by the owner, backed up offline ([UPDATES.md](UPDATES.md) §4.1, §9) |
| Channels | `latest-stable.json`, `latest-beta.json` on GitHub, chosen in the app; a beta is promoted without a new build ([UPDATES.md](UPDATES.md) §3.4) | both hosted and tested |
| **Licence notices. Blocks the first installer, also an unsigned one** | not done: nothing puts them into the installed app | every installed copy holds `NOTICE` and the licence of the bundled Inter font (`LICENSE.txt`, OFL-1.1), as resources of the bundle or shown in About; checked on an installed build on each platform ([review](../reviews/2026-12-30-inter-font.md), N3) |
| Source correspondence | tag per build, About links the repository | tag and commit shown in About |

SmartScreen warns about new signed files too until reputation builds.

### Signing options for an individual

| Option | Price | Note |
|---|---|---|
| Apple Developer Program | US$99/year | required for notarisation and Sign in with Apple |
| SignPath Foundation | free | open-source projects that are **already released**, without proprietary components or commercial dual licensing; publisher shown is SignPath Foundation; approval of every release. The logo's rights and the paid plans must be cleared with them first |
| Certum open-source cloud | about €49 (third-party figure, weak) | fallback |
| OV certificate | US$150–300/year | key on hardware or cloud HSM |
| EV certificate | US$400+/year | no SmartScreen advantage; not worth it |
| Azure Artifact Signing | about US$9.99/month | **not for individuals in the EU** |
| Microsoft Store (MSIX) | free signing | Tauri does not build MSIX natively |

Recommendation: after the first unsigned test release, ask SignPath; fall back to Certum. The owner decides.

### Update tests (pulled forward)

The executable test plan is [UPDATES.md](UPDATES.md) §8, run with a local server and a throw-away key. This table is its summary and is filled in for each release.

| Test | Pass |
|---|---|
| Signed test update stable and beta, all targets possible | installs, data intact |
| Wrong key, modified file, old build announced as new | rejected, app unchanged |
| Manifest unsigned, changed, of the other channel, or older than one already seen | refused; so a withdrawn build or a beta cannot be pushed to a student on stable. **Not covered:** withheld news, and an old genuine manifest on a computer that has not seen a newer one ([UPDATES.md](UPDATES.md) §4.2) |
| Version that crashes at start | after two abnormal ends a dialog without the web view finds and installs the repaired version |
| Default path on Windows | no administrator prompt |
| Interrupted download / install (kill, power off, disk full) | old or new version starts; database intact |
| Update with schema change | pre-migration backup made; failed migration restores; older app on newer data is read-only |

**What the CI run cannot prove** (`update-install.yml`; [review of step 3](../reviews/2026-12-31-updates-step3.md)). None of it is done; all of it is needed before a real release:

| Check | Needs |
|---|---|
| No administrator prompt | a virtual machine with an **ordinary Windows account** and default settings. The hosted runner works as administrator, without prompts |
| Security software leaves the guard and the installer alone, or the app copes | a virtual machine with Microsoft Defender at its defaults, and one with the antivirus product that removed builds on 2026-12-30 |
| Sign-out and shutdown in the first minute of a hidden start | by hand, in a virtual machine: the next start must be an ordinary one |
| Windows ARM64 | **untested:** nothing of the installation has run there |
| macOS | **untested:** the exchange of the program and the restart have never run |

### Production credentials and items still needed (all owner)

GitHub repository; updater signing key; Windows signing identity; Apple Developer membership, Developer ID, notarisation API key; Sign in with Apple key (rotate every 6 months); Google OAuth client; domain; SMTP account and DNS records; Supabase production project and keys; Stripe live account, keys and webhook secret; AI provider keys (Mistral, Anthropic, OpenAI; speech and image providers once chosen); page-signing key; App Store Server API key; Google Play service account; hosting for update manifests and success pages.

## Open questions for the owner

| # | Question | Recommended default | Alternative | If deferred | Decide by |
|---|---|---|---|---|---|
| 1 | Do you have, or can you borrow, a Windows ARM64 device? | get one or a named tester | ship ARM64 labelled unverified | ARM64 stays compile-and-CI only | before M4 |
| 2 | How will macOS be verified? | used M1 Mac | rented cloud Mac or beta tester | no verified macOS release | before M1 ends |
| 3 | macOS minimum 14 or 15? | 14, unless the support check says otherwise | 15 | build config stays provisional | M0 |
| 4 | Which low-end Windows PC is the reference? | N100 mini PC or laptop, 8 GB | an existing older PC, documented | performance targets stay unmeasured | before M1 ends |
| 5 | Signing purchases | decide after the first unsigned test release: SignPath if its conditions fit ([UPDATES.md](UPDATES.md) §4.3), else a paid certificate; Apple program before a public Mac beta | unsigned preview for testers | no trustworthy installers; Smart App Control and antivirus programs may stop updates | before a public beta |
