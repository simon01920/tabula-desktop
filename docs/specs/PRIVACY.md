# Student privacy assessment

Status: P1 proposal, nothing implemented. **Not legal advice:** the legal facts here need checking by a qualified person before launch. Related: [SECURITY.md](SECURITY.md), [ENTITLEMENTS.md](ENTITLEMENTS.md), [SYNC_CONTRACT.md](SYNC_CONTRACT.md), [AI_AND_COSTS.md](AI_AND_COSTS.md), [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md), [READ_ALOUD.md](READ_ALOUD.md), [../ARCHITECTURE.md](../ARCHITECTURE.md).

Labels: **VERIFIED** (source and date given), **PROPOSED** (our design choice), **UNKNOWN**.

## 1. Principles (PROPOSED)

1. No account and no age question for local use. No school data leaves the device unless you start a share, a link import or a lookup (section 2).
2. No ads, no third-party analytics, no trackers.
3. Nothing goes to AI unless the student starts it and has seen exactly what will be sent.
4. Accounts and sync are optional; turning them off never removes local features.

Network traffic without an account: the automatic update check (at most once in 24 hours, and once more before a waiting update is installed; the host sees the IP address; can be switched off), and, only when the student starts them, share-code upload or lookup, holiday lookup, calendar-link import, an embedded website or video in a note (asked for once when it is made, then loaded by its site each time the note shows it) and one-time downloads: a voice pack for read-aloud and a dictionary pack for spell-check (per language), and the speech-recognition pack for dictation and lesson recording. All are in the tables below; state all in the privacy notice.

**School connections** ([SCHOOL_SYNC.md](SCHOOL_SYNC.md)): nothing built so far talks to a school. Signing in to one comes in a later step, and this document gets its data flow before that step is built.

**Calendar files** (built 2027-01-02): a file that the student chooses is read on this computer only. It is not copied and not sent, its path and name are not stored, and its text stays in memory until it is imported or the app closes. Descriptions and attendees of events are not read.

## 2. Data map (PROPOSED)

| Data | Stays on device only | Syncs to Supabase (signed in) | Leaves for server AI |
|---|---|---|---|
| Timetable: subjects, lessons, rooms, teacher names, changes | until sign-in | yes | no |
| Tasks, exams, topics, reminders | until sign-in | yes | only text the student selects |
| Absences (may reveal illness) | until sign-in | yes (see question 8) | never |
| Note content and history, handwriting and marks on documents | until sign-in | yes, as change operations | never handwriting; only selected text, or text extracted from a selected file |
| Files in subjects and notes (any type), web links | until sign-in | yes, private storage; larger files stay on the computer | only text extracted from a selected file; never the file |
| Photos: the place, time and camera that the camera wrote into the file | **kept: the file is stored exactly as it is**, also in "Save a copy" and exports, so whoever gets the file gets these too | yes, inside the file | removed from any copy sent to AI (none is sent today) |
| Websites and videos embedded in a note: address, title, view, height | until sign-in. **When a note with an embedded page is shown, that website is contacted and sees the visit as in a browser: IP address, browser type and its own cookies, but not the note.** A switch in Settings loads embedded pages only on a click (off by default). This happens on every computer that shows the note, also on a second one that received it by sync, or one that got it from somebody else. Sync itself contacts no website | the block with these values, never the page's content | never, neither block nor page |
| Flashcards, quizzes, review history and quiz attempts (answers and results) | until sign-in | yes | generation source only; review history and attempts never |
| Spell-check: the note's text | always | no | no |
| Own spelling words (may be names of people) | until sign-in | open (EDITOR S3); a removed word is emptied at once, but can remain in local backups | no |
| Dictionary pack download (once per language; GitHub) | the host sees the IP address and which language is downloaded; nothing about the notes | no | no |
| Dictation | always: the sound is turned into text in memory and never stored | the resulting note text only | no |
| Lesson recording: the sound (Ultra) | always. Kept only until the transcript is complete, then deleted; if it fails, until it succeeds or the student discards it. Not in backups or exports | **never** | **never** |
| Lesson transcript and notes (Ultra) | until sign-in (recording needs an account) | yes, transcript as a private file, notes as note content | the passages the student sends, with subject, lesson date, topic, language and school level |
| Speech-recognition pack download (once) | the host sees the IP address and that the pack is downloaded | no | no |
| Acceptance of the lesson-recording terms | a local copy | yes: account, text version, language, time | no |
| Settings | until sign-in | the shared ones | language, count or length, and for pages the school level |
| Device record: a random device ID and a random clock number, both made by the app. No device name, model, serial number or location | until sign-in | yes, one row per installation | no |
| Search index, local backups, window layout, logs, scheduled OS notifications | always | no | no |
| Auth tokens | OS keychain | issued by the server | as the request's login proof, never forwarded to the AI provider |
| On-device flashcards, quiz, mind map, outline summary: input | always | resulting cards and blocks only | no |
| Read-aloud ([READ_ALOUD.md](READ_ALOUD.md)): the text read | always: spoken by a voice on the device | no | no |
| Read-aloud voice pack download (once per language; from GitHub, fallback Hugging Face) | the host sees the IP address and which language pack is downloaded; nothing about the notes | no | no |
| AI results (quiz, summary, mind map, page, audio, infographic) | until sign-in | yes, as blocks or attachments | only if later selected for a new request |
| Update check and download ([UPDATES.md](UPDATES.md)), no account needed. **Check:** reads one public file; the request carries no app version, platform, account or device identifier. **Download:** the address of the file shows the new version and the platform. The host sees the IP address both times. The number for staged roll-outs stays on the device. Settings, Updates: switching off "Look for updates once a day" stops automatic checks; then the app cannot tell about security problems either | the host (GitHub; reserve: the project's own domain) sees the above | no | no |
| Share code (optional, no account needed): one timetable, including teacher, room and building; optionally open tasks and exams. No absences, grades or attachments | uploaded to the share service only after the student agrees | no | no |
| Holiday lookup: country, language, date range (years). The region is chosen on the device | sent to the holiday sources only on request | no | no |
| Calendar-link import: the link (may contain a private token) is requested from its host; never stored or logged | only on request | no | no |

Exports, printouts and backup files are under the student's control once saved and contain personal data in clear text. Say so on the export screen.

**Why the device record exists:** sync must know which installation wrote which change, so that nothing is lost or applied twice. It is not used to recognise a person or for statistics. A new record is made after every restore. Records of old installations stay as long as the account, because note changes refer to them; they are deleted with the account or with "Delete cloud data". The same IDs appear inside note history and in workspace exports.

### What each service receives and keeps

| Service | Receives | Retention | Status |
|---|---|---|---|
| Supabase (Auth, Postgres, Storage, Realtime, Edge Functions) | email, login provider ID, IP, synced data, usage and entitlement records | data until deleted; logs 1 day (Free) / 7 days (Pro plan); backups none (Free) / 7 days (Pro) | VERIFIED [pricing](https://supabase.com/pricing), 2026-12-29 |
| Stripe (Ultra only) | name, email, billing address, payment details, tax data, internal account ID. Never school data | no fixed period: as long as services, law, tax and fraud rules require. Services not directed to under-13s | VERIFIED [privacy policy](https://stripe.com/en-sk/privacy), 2026-12-29 |
| AI providers (table below) | only what that table lists for the chosen feature | per provider | see below |
| SMTP provider (TBD) | email address, login code or link | delivery logs, period per provider | UNKNOWN until chosen |
| Sign in with Apple | the student authenticates at Apple; we receive an identifier and an email (possibly a relay address) | Apple's own policy | PROPOSED: request email only |
| Google sign-in | same at Google; we may receive email, name, picture link | Google's own policy | PROPOSED: request the minimum, do not display or fetch the picture |
| Apple / Google purchase verification (Pro) | purchase tokens and transaction IDs from the mobile apps | entitlement records kept while needed for accounting | see [ENTITLEMENTS.md](ENTITLEMENTS.md) |
| Share-code service (mobile parity, [assessment](../ASSESSMENT.md) P-153, P-157): Cloudflare Worker and KV run by the Tabula developer | the compressed timetable and the sender's or reader's IP (used for rate limiting, not stored by the service code) | 30 days, then expires | reported **not deployed**; region UNKNOWN (not pinned in its configuration); Cloudflare's own log retention UNKNOWN |
| Update host: GitHub Releases, which hands file requests on to `release-assets.githubusercontent.com` (also GitHub) | IP address and technical request data; on a download also the new version and the platform in the address | GitHub's own policy; we receive no list of who checked | PROPOSED, not built |
| Reserve update address on the project's own domain, asked only if GitHub gives no valid answer | the same | **run by the project**: access logs off or deleted within 30 days (PROPOSED); nothing exists there today | PROPOSED, not built |
| Holiday sources: `openholidaysapi.org`, and `date.nager.at` for countries it does not cover | country, language, years, IP | UNKNOWN | operators, hosting region and terms UNKNOWN |
| Embedded website, and YouTube or Vimeo for their videos (chosen by the student, or by whoever wrote a shared note) | IP address, browser type, the page asked for, on Windows the app's fixed address `http://tauri.localhost` as the referring page; once a request by the app itself for headers and title | that site's own policy. YouTube is loaded from `youtube-nocookie.com`, Vimeo with `dnt=1` | built 2027-01-01 |
| Calendar-link host (chosen by the student, e.g. a school) | IP and the requested link | that host's policy | UNKNOWN |

### What leaves for server AI, per feature

Features, plans and gates: [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md). "Text model" means **Normal**: Mistral Small 4 or Large 4 (EU endpoint), or, for Ultra only, with the Smarter toggle and its disclaimer, Claude Sonnet (processed US/global) or GPT (EU only if our project is eligible).

| Feature (plan) | Leaves the device | Goes to |
|---|---|---|
| Flashcards (Pro, Ultra); quiz, summary, mind map (Ultra) | selected text or extracted file text, block numbers, language | text model |
| AI-written page (Ultra) | selected blocks, language, school level, subject, topic, optional goal, theme values, size limit | text model |
| AI audio (Ultra): 1 script, 2 speech | 1: selected blocks and language. 2: **only the script** | text model, then a speech provider (PROPOSED: Google, or Azure as fallback) |
| Infographic (Ultra): 1 brief, 2 picture | 1: selected blocks and language. 2: **only the brief**, not the note | text model, then an image provider (PROPOSED, undecided: Google, OpenAI or Black Forest Labs) |
| Lesson notes (Ultra) | the selected passages of the transcript, subject, lesson date, topic, language, school level | text model |

| Provider kind | How long it keeps what it receives |
|---|---|
| Mistral | logs about 30 days (secondary source, recheck) |
| Anthropic | deleted within 30 days; flagged content longer |
| OpenAI | abuse logs up to 30 days |
| Speech and image providers (Google, Azure, OpenAI, Black Forest Labs) | UNKNOWN for these services: read before launch |

The three text figures come from P1 research (2026-12-29); recheck when contracts are chosen.

**Short-lived result copy:** so a retried request returns the same result, our server keeps the request ID, content fingerprint and generated result until the app confirms receipt, or 24 hours; the source text is not stored ([AI_AND_COSTS.md](AI_AND_COSTS.md)). **Report a mistake** sends us the reported result after showing it; the automatic report of a page that fails the app's check carries identifiers only, no content (PROPOSED).

Our own server must not log request bodies of AI calls. Keep counts, sizes, model name, time and result status only.

## 3. Minors: eligibility and consent

### Facts

| Fact | Status |
|---|---|
| GDPR Art. 8: where an online service offered directly to a child relies on **consent**, a child under 16 needs parental consent; states may lower the age to no less than 13. It does not decide processing on other legal bases, nor whether a minor can sign a contract | Regulation text ([GDPR](https://eur-lex.europa.eu/eli/reg/2016/679/oj), not re-read for this draft); interpretation needs professional confirmation |
| Slovakia: 16. Below 16 the legal guardian must give or approve consent, and the controller must make reasonable efforts to verify it (Act 18/2018 §15, repealed from 2027-01-01 by Act 339/2026, in which we found no age rule; the 16 of GDPR Art. 8 would then apply, to be confirmed by a lawyer) | VERIFIED [Act 18/2018](https://static.slov-lex.sk/pdf/SK/ZZ/2018/18/ZZ_2018_18_20260818.pdf), 2026-12-29; [Act 339/2026](https://static.slov-lex.sk/static/SK/ZZ/2026/339/20270101.portal), 2026-12-30 |
| US COPPA (under 13): amended rule compliance date 2026-04-22; applies to child-directed services or with actual knowledge | [Federal Register](https://www.federalregister.gov/documents/2025/04/22/2025-05904/childrens-online-privacy-protection-rule) via search, 2026-12-29 |

Other countries: **weak sources, all need professional confirmation** (secondary sites, 2026-12-29).

| Age | Countries |
|---|---|
| 16 | Germany, Poland, Hungary, Netherlands, Ireland |
| 15 | Czechia, France |
| 14 | Austria, Italy, Spain |
| 13 | Belgium, Denmark, Sweden (sources conflict for Denmark and Sweden) |

### Flows

**Owner rule:** anyone can create an account. Registration asks "are you 18 or older"; without that confirmation the account and every on-device feature work, Google-backed features stay locked, and the student can confirm later in Settings.

| Step | Behaviour |
|---|---|
| Install and local use | no age, no account |
| Create account | an unticked "I am 18 or older" box, not required. We store only "confirmed: yes" and the date; no birth date |
| Confirm later | Settings, also linked from any locked feature |
| Take back (PROPOSED) | Settings, for a mistaken confirmation. The server deletes it, records that on the server side, and Google-backed features lock again at once |
| Google-backed AI (speech, images) | needs the confirmation; the server checks it before reserving or sending anything |
| Other server AI (Mistral, Anthropic, OpenAI, others) | each provider has its own age condition, enforced by the server ([AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md) §2). Users without the confirmation: **OPEN** (question 5): either the confirmation unlocks all server AI, or a guardian-consent step is built |
| Guardian consent (only if question 3 or 5 chooses it) | email the guardian a plain notice and confirm link; store who, when, which text version; the guardian can withdraw and request deletion. Needs a legally adequate verification method |
| Buying Ultra | on Stripe's page; minors need question 6 answered |

Self-declared age can be false. Say this honestly in internal records; do not collect ID documents.

## 4. Explanation text for students (PROPOSED guidelines)

- Aim at a 13-year-old reader: short sentences, everyday words ("saved on this computer", "sent to our server in the EU"), no legal terms without explanation.
- Explain at the moment of the decision (sign-in, sync, AI, export, delete), in two or three lines, with a "more" link.
- Always say: what, where, why, how to undo.
- Equal-weight buttons; no pre-ticked boxes, guilt wording, countdowns or nagging.
- Translate into every app language, including Slovak, and check the translation; never assemble sentences from fragments.
- Deleting is not instant in history. Example wording: "Text you delete from a note stays in the note's history on this computer and, if you sync, on our server, for some time."
- Suggest asking a parent for account and payment decisions. A separate full privacy notice for adults stays linked.

## 5. Teachers, classmates and sensitive content

- Teacher names appear in timetables and notes; notes and photos may include classmates. These are other people's personal data. PROPOSED: teacher field optional, free text, no profiles, ratings or photos of teachers, no people directory, and teacher names are not sent to AI unless they sit inside the selected text (shown in the preview).
- Lesson recordings contain the voices of teachers and classmates. The student confirms once that everyone recorded has agreed. The sound stays on the computer and is deleted when the transcript is complete; the transcript can contain what other people said and is stored and synced like a note. Tabula makes no voice profiles and does not tell speakers apart.
- Opening a file in another program hands it to that program; what the program does with it is outside Tabula.
- Share codes and links: the mobile format includes teacher, room and building. PROPOSED: keep parity, list them before sharing, and offer a switch to leave them out. Anyone holding the code or link can read the content.
- Students may type health, religion or family information (GDPR special categories). We do not ask for it, do not analyse it, and warn on the AI preview screen not to send it. See question 8.
- Sensitive uploads (ID cards, medical notes, pictures of people): no automatic upload for AI; only text extracted from explicitly selected files is sent; no content scanning is claimed.

## 6. Server generation rule (PROPOSED, required by the brief)

1. Starts only from an explicit button or command. Never automatic, never as a fallback from on-device generation.
2. A preview shows the **exact text** that will be sent and, for files, the extracted text with file name and page range, any other fields sent (page: school level, subject, topic, goal; audio and infographic: the script or brief), plus model, provider and region, both providers where there are two. The file itself is not sent. The bytes sent equal what is shown: nothing hidden such as teacher names or other pages (fixed instructions and language are described).
3. Scope is a selection, one page or chosen files. Choosing a "subject" means listing each page with its own checkbox. **Never a whole notebook or workspace in one action.** Audio and infographics are two steps, each with its own preview.
4. Cancel costs nothing. "Do not show again" may shorten the explanation but never removes the preview.
5. Results are previewed; the student edits, accepts or rejects.

## 7. GDPR rights mapped to app features (PROPOSED)

| Right | App feature | Milestone |
|---|---|---|
| Information | privacy notice in Settings and at sign-up | M3 |
| Access and portability | "Export workspace" (local: JSON, Markdown, ICS, attachments) and "Download my account data" (server rows, files, consent and purchase records) | M1–M3 |
| Correction | normal editing; change email in account settings | M3 |
| Erasure | "Delete account" in the app (re-login, cancel Stripe subscription, delete files, rows, user); separately "Delete data on this computer". Store purchases (Apple/Google) must be cancelled in the store: say so. A purchase record is kept without the user ID until its store contract and last usage month end, so that one purchase cannot be moved to a new account for a fresh allowance ([ENTITLEMENTS.md](ENTITLEMENTS.md)) | M3 |
| Restriction / objection / withdrawal | sign out, pause sync, do not use AI; guardian withdrawal by email | M3 |
| Requests we cannot self-serve | a contact address; GDPR gives one month to answer (Art. 12(3)) | before beta |

Deletion does not instantly clear server backups (expire within the backup period), issued tokens (until expiry), other devices (signed out on next connection, then asked: "Keep a local copy on this device" (default) or "Remove from this device"; no silent wipe of local data, [SYNC_CONTRACT.md](SYNC_CONTRACT.md); owner choice, question 11), or accounting records we must keep by law.

## 8. Hosting, retention, AI training

- **EU hosting:** choose a specific Supabase region, PROPOSED `eu-central-1` (Frankfurt); the generic "Europe" option may pick London or Zurich ([regions](https://supabase.com/docs/guides/platform/regions), 2026-12-29). The [Supabase DPA](https://supabase.com/legal/dpa) includes standard contractual clauses; sub-processors may process elsewhere. "EU hosted" must not be read as "never leaves the EU" (Stripe, Apple, Google, and AI providers: Smarter with Sonnet is processed US/global; EU processing by speech and image providers is UNVERIFIED).
- **Retention (PROPOSED, question 7):** active account: until the student deletes; deleted pages: 30 days then purged; **text deleted inside a note** stays in that note's operation log for the history period (90 days proposed; without limit while local pruning is off, as in v1, see [ADR-0003](../adr/0003-editor-persistence-and-authority.md); server operations are not pruned until a server policy exists); deleted account: immediate, gone from backups within 7 days; inactive account: warn after 24 months, delete after 27; our server logs: 30 days maximum; AI request content: not stored by us (generated results are kept up to 24 hours, section 2; saved pages, audio and images are the student's attachments).
- **Provider training:** require no training on our data, short retention and a signed DPA; age conditions are handled by the gates in section 3. A server switch can turn off any provider. Details: [AI_AND_COSTS.md](AI_AND_COSTS.md).

## 9. Diagnostics and analytics (PROPOSED)

- No analytics. No automatic crash upload in v1.
- Local logs only, rotated (7 days, size cap). Never log note content, file text, titles, subject or teacher names, file paths, emails, account IDs, tokens or codes. Use event names, error codes, sizes and timings.
- "Create support report": opt-in each time, built locally, **shown to the user before saving**, contains app/OS/WebView versions, settings flags, database schema version, integrity-check result, error codes and counts. The user attaches it to a message themselves. No screenshot or database included.
- A test seeds recognisable fake secrets and fails if they appear in logs or the report.

## Open questions for the owner

| # | Question | Recommended default | Strongest alternative | If deferred | Decide by |
|---|---|---|---|---|---|
| 1 | Who is the data controller and seller (private person, sole trader, company), and which contact address is published? | registered sole trader with a role email, confirmed by an accountant | a company | no privacy notice, processor agreements or Stripe live mode | before M3 |
| 2 | Which countries at launch? Is the US in scope? | EU/EEA, Slovakia first; no US | include US with COPPA work | age rules and notices cannot be finalised | before M3 |
| 3 | Anyone can create an account (owner rule). Do users under the consent age (16 in Slovakia) need guardian consent for account and sync? (depends on question 4) | get professional advice before launch | guardian-consent step for account and sync | sign-up text and records cannot be finished | M3 design start |
| 4 | Legal basis for account and sync (contract or consent), and can a minor make that contract? | get professional advice; design as if Art. 8 applies | rely on contract with a documented assessment | age gate and wording may need rework | M3 design start |
| 5 | Server AI from non-Google providers for users without the 18+ confirmation (choice 7 in [AI_STUDY_TOOLS.md](AI_STUDY_TOOLS.md)) | no recommendation: owner's call | (a) the confirmation unlocks all server AI (stricter than the rule so far), or (b) build guardian consent | under-18s get no server AI, since no consent step exists | before M3 AI work |
| 6 | May minors buy Ultra? | 18+ buyers only (parent buys), stated at checkout | allow with guardian approval | billing text, refunds and withdrawal flow unfinished | before Stripe live |
| 7 | Retention periods in section 8 | as proposed | shorter (inactive 12 months) or keep until deleted | no retention job, notice incomplete | before M3 release |
| 8 | Extra protection for absences and special-category text? | sync like other data, warn in notice, excluded from AI | keep absence reasons on device only | sync schema may need a later change | before M3 schema freeze |
| 9 | Will it be sold or offered to schools? | no, students only for v1 | school licences (needs DPAs, school as controller) | no effect while unsold; do not market to schools | before any school outreach |
| 10 | Crash and usage reporting | none; opt-in support report only | opt-in EU-hosted crash reporting with scrubbing | fewer field bug reports | before beta |
| 11 | Other devices after account deletion (SC-5 in [SYNC_CONTRACT.md](SYNC_CONTRACT.md)) | sign out and ask; keeping a local copy is the default | wipe on next contact | the deletion text cannot be written | M3 design |

Also needed from a professional before launch: privacy notice, terms, imprint, records of processing, breach process, a data protection impact assessment (children's data may require one), and EU withdrawal-button rules.
