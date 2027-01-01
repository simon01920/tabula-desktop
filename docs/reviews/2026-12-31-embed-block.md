# QA review: embeds, pictures and files in notes (schema amendment)

Date: 2026-12-31. Reviewer: independent QA; wrote none of the text. Documents only, reviewed as uncommitted changes on `feature/shell` at `5a6d780`. The app was not started. Checked against the pinned sources (tauri 2.13.1, wry 0.58.2, the Yjs binding, `tabula-notes`), in scratch copies.

## Verdict: PASS WITH CONDITIONS

The amendment is honest about being an exception, complete in the tables, and what the owner asked for. The security section is right in its main claim: I read the same sources and a framed site gets no command. C1 to C3 belong into this change, C4 to C8 into the text before the code of N12 and N14 is written.

## Conditions

**C1. Commit the documents together with the Rust list.** `EDITOR_SCHEMA.md` is read by a test, so committing it alone breaks the gates of `feature/shell`. I tried the change as described in §6: `the_list_is_the_specification` and the tests of all blocks pass; a fifth attribute and a `url` of 4,097 units are refused.

**C2. The list "What a new row needs" (EDITOR_SCHEMA §6, line 257) misses two places.** Both were tried with the block added to the allow-list:

| Place | Today | Consequence |
|---|---|---|
| `Note::plain_text` in `tabula-notes`, from which the search gets its text | gives nothing for an `embedBlock` or a `caption` | EDITOR lines 327 and 342 promise that search finds title, address and caption. It would not |
| `REFERENCES` in `recovery.rs` | has no `url` | an embed swallowed by a merge is **not** offered back; a homework block or a picture is |

Add to the table:

> | Rust, text for search and history, `Note::plain_text` | `title` and `url` of `embedBlock`, `caption` of `image`, each on a line of its own; a test finds a note by each |
> | Rust, `crates/tabula-notes/src/recovery.rs`, `REFERENCES` | `"url"`; the test `every_reference_inside_a_moved_block_is_offered_back` also picks `url` |

**C3. Two merge cases are missing in EDITOR_SCHEMA §2.2 (line 155), and one loses text.** I ran 14 cases on the pinned binding, each with both orders of device numbers, `caption` and the file's `width` included. Both devices always end equal, and the rows of the table are right. Missing:

> | makes an embed out of a link | types behind that link | the embed stays and **the typed text goes**: lost-text recovery (ADR-0003) has to offer it |
> | both make an embed out of the same link | | two equal embeds |
> | moves a block | changes its caption, title, height or view | the block stands at the new place with the old value; the change is lost and not offered, as with every attribute |

The first row also needs a line in §6: "gives a recovered-text entry", as for toggles.

**C4. Local addresses (SECURITY §4.2, line 92): `.localhost` is missing.** `https://anything.localhost` passes the written rule and leads to the student's own computer. Replace the beginning by:

> not framed and not asked, compared without a dot at the end: `localhost` and every name under `.localhost`, names without a dot, `.local`, `.internal`, `.home.arpa`, and addresses that are …

Add `https://x.localhost` and `https://localhost.` to the test in §13.

**C5. A frame swallows drags.** Nobody mentions it. The app sees no pointer event over a frame, so dragging the lower edge stops as soon as the pointer enters it. Worse, a file dropped on the frame goes to the website, not into the note. Add to EDITOR §2.4:

> While a drag of any kind is over the window, and while a height is dragged, frames take no pointer events (`pointer-events: none`): a file dropped there goes into the note, never to the website.

**C6. New windows (SECURITY line 91).** The handler of wry does not say whether the student clicked. As written, a hostile page could open a browser tab every second as long as Tabula is in front. Replace "only while Tabula is the active window" by:

> only while Tabula is the active window **and the focus is in a frame that the student entered** (by a click or Enter; EDITOR §2.4 takes back any other focus)

**C7. The one unprotected command (SECURITY line 88) is wider than "our" commands.** On Windows, when the normal way for commands fails, Tauri itself falls back to messages. Large answers, from 8 KB on, then wait in the same store under counting numbers, and any frame that has the key can fetch them (read in `ipc/protocol.rs` and `ipc/channel.rs`). It needs a fault first, so the risk is small. Add:

> Tauri also uses it by itself for large answers when `ipc.localhost` cannot be reached. The built app is tested not to fall back, and a fallback is written to the log.

**C8. The request by Rust (SECURITY line 93, EDITOR line 271) leaves four things open.** Add:

> The User-Agent is `Mozilla/5.0 (compatible; TabulaDesktop/<version>)`, no language, account or device value is sent. A wrong certificate counts as "no answer"; there is no way round it. The 512 KB count after decompression. The page's character set is respected for the title, else the title is left out.

## Should fix

| # | Where | Point |
|---|---|---|
| S1 | PRIVACY line 25 | Say plainly that **the second computer contacts the site too**. Add: "This happens on every computer that shows the note, also one that received it by sync or from somebody else. Sync itself contacts no website." |
| S2 | EDITOR §2.5 | SVG: add "always through `<img>`, never put into the page, so nothing inside it runs or loads" |
| S3 | EDITOR §2.5 | Location in photos is not decided. My proposal, by the owner's rule: "A picture is kept exactly as it is, also in exports, with the place where it was taken if the camera wrote it. Only a picture sent to AI loses it (AI_AND_COSTS)." One sentence in PRIVACY, no question to the student |
| S4 | SECURITY line 58, `tabula-file:` | Add: "The type comes from Rust's look at the first bytes, not from the name. The answer has no `Access-Control-Allow-Origin`: a framed site that knows an ID can neither read the file nor its pixels." Tauri adds that header to its own protocols, not to ours, so do not copy the code of `asset:` |
| S5 | EDITOR line 346 | One picture of 100 megapixels needs about 400 MB when shown. Keep the limit, but load pictures only near the visible part, and test a note with 20 photos of 48 megapixels |
| S6 | AI_STUDY_TOOLS §5.3 | The outer page is sound. Write down that **both** frames carry `sandbox="allow-scripts"`: without it the outer page would count as local for Tauri, and with an empty `sandbox` the inner script could not run |
| S7 | SECURITY §13 | On macOS every frame can reach wry's message handler, and wry unwraps the frame's address there. Add to the hostile test: messages from `about:blank`, `srcdoc`, `blob:` and `data:` frames must not end the app (read, not run) |
| S8 | EDITOR §2.5 | Say that captions are not spell-checked, and that there are no separate subtitle files in M1 |

## The questions

**1. Schema.** The freeze section, §1 to §6 of EDITOR_SCHEMA and the copy rules agree with each other: 42 nodes. No older build exists and every build from now on knows the block, so the rule for unknown nodes is not needed for it; a later attribute raises the number. Each string has a limit. Rust refuses only unknown names and more than 4,096 units; a `javascript:` address from outside is **accepted** and stopped by the reader and by `frame-src`, as the document says.

`caption` as plain text is acceptable. It costs formatting and links, which Notion has; adding them after the first release raises the number, so this is the moment to object. `width` on a file is clean.

**2. Security.**

| Question | Answer |
|---|---|
| Commands from a frame | refused. All our commands are in the app's manifest, so the permission check runs; a remote origin has none. An address without an origin of its own (`null`) is not even parsed |
| "Frames see the invoke key" | on Windows only, because start-up scripts go into every frame there. The key alone gives nothing: the request needs the `Origin` header, which the browser writes. `http://tauri.localhost` cannot be the origin of a foreign page. Closed, except for C7 |
| `allow-scripts` with `allow-same-origin` | players need it. It gives the site its own cookies and storage, nothing of ours, as long as the app is not on `https:`. The rule on `useHttpsScheme` is right and important |
| Top window, downloads, camera, microphone, location, clipboard | not given, by `sandbox` and `allow`. wry asks nobody on its own |
| `frame-src https:` against a list of sites | justified: the owner wants any website. The price, that script inside the app could send data out through a frame, is stated openly |
| Path tricks in `tabula-file:` | not possible: it takes an ID, never a path |
| Public name that leads to a local address | a known limit in the frame, stated. Accept it |

**3. Privacy.** Nothing is asked before the student's choice, and later only by the frame itself. A card never contacts anyone. See S1. The switch in Settings, off by default, fits the owner's rule.

**4. Sound, video, pictures.** The rule of display is right and needs no node. A file that only looks like a video gives the plain card after the error. HEIC as a card is honest, but it is the usual iPhone photo: the converted preview should not wait long.

**5. Plan.** N12, N13 and N14 are in the right order and tiers. **N14 (a) is too late:** it waits for N5, but the editor's schema is being written now. Replace in PLAN line 113 "(a) N5" by:

> (a) together with the first commit of N5's Tiptap schema; until (c) the block is shown as its card, without a request

Until then nothing else blocks the editor. N13 and N14 (c) wait for the drawings.

## Not checked

Nothing ran in a built app: frames, focus, full screen, YouTube on either system, formats of sound and video. macOS was only read. The rules of YouTube and Vimeo were not looked up again. `SYNC_CONTRACT.md` was named as changed but is not, and needs no change.

---

# Re-review, 2026-12-31

## Final verdict: PASS

C2 to C8 and S1 to S8 are in the text, and the lead's decisions are the same in every document. **The documents may be committed together with the Rust change (C1), once its gates are green.** That code was being written during this review and is not judged here.

## Two points in dispute

**C3: prevented, the author is right.** I ran the new rule on the pinned binding: one device makes the embed above the paragraph and leaves the paragraph, the other types behind, before or inside the link, adds a line, splits it, makes it a heading, or makes an embed as well; in six surroundings and both orders. The typed text was always there. The old way, the embed in place of the paragraph, lost it again. In all 168 runs both devices ended equal. The rule must hold in the editor's code: its test belongs to N14.

**C7: the author is right, my reading was wrong.** I had looked at the Rust side only, where the store would be used if the message did not say that `ipc.localhost` failed. But the page's script (`scripts/ipc-protocol.js`) always says so on the desktop: it uses messages only after such a failure and then sends `customProtocolIpcBlocked: true`. Rust then gives the answer directly to the page. Nothing lies in the store. What the specification says now is correct: no `Channel` in our commands, the reason, and the test of §13, run again with every Tauri update.

## C6: one window for each entry

**Enough.** A hostile page cannot open a tab every second any more. The worst case is one tab each time the pointer passes over the frame, because the page can give itself the focus at that moment. Say this plainly in SECURITY; now it only says that the page may use up the one window.

**What N14 should try first,** before native code: `navigator.userActivation.isActive` in the app's own page. By the HTML standard a mouse press or key in a frame also counts for the pages around it, whatever their origin. Opening a window uses it up, so the app has to look at it regularly while the pointer or the focus is in the frame; a press comes some time before the click that opens the window. If it works in both web views, it gives "one per click" on both systems:

> Allowed is a window that follows a mouse press or key within one second, seen through `navigator.userActivation`. If a web view does not report presses inside a frame: one for each entry, as below.

This is from the standard, not tried in WebView2 or WKWebView.

## Not checked

As before: nothing ran in a built app.

---

# Code: the allow-list, 2026-12-31

Reviewed: the uncommitted change in `crates/tabula-notes` and `apps/desktop/src-tauri/src/commands/tests/notes.rs` on `feature/shell`, on top of `5a6d780`.

## Verdict: PASS

**C1 is done. The documents and this code may be committed together; they must be one commit.** No blocking finding.

## What was checked

| Question | Result |
|---|---|
| The rows | `embedBlock` (`blockId`, `url`, `view`, `height`, `title`), `caption` of `image` and `width` of `fileAttachment` are as in EDITOR_SCHEMA §2 and §6. Nothing else in the list changed. The list holds names only. Types, optional or required, group and content rules are not known to the Rust check, for any block, as §6 says |
| Unusual embeds | Refused: an unknown attribute, 4,097 units, lists, an object, null, undefined, binary. Accepted, as for every block: an embed with content or in a place the editor forbids, such as a table cell. Its text is not lost: search and recovery both give it |
| Any `url` string accepted | Right. EDITOR_SCHEMA §2.2 and §6 and SECURITY §4.2 give the address rules to the editor and the reader. Nothing in Rust follows or opens the value. Search returns plain text with ranges, recovery returns text and JSON values, and no code in the interface puts either into HTML |
| Search | `title`, `url` and `caption` stand once each, on lines of their own, in document order. A deleted embed gives no text. Indexing replaces the whole text of a page, and first indexing and a rebuild use the same function |
| Recovery | Order is kept: text before, embed, text after. An embed deleted on purpose is not offered |
| Tests can fail | Seven faults put into a copy, each found: no `url` in `REFERENCES`; no embed text; no caption text; a fifth attribute; `caption` missing; the file's `width` missing; the limit one higher |

A probe in the copy put an embed into eleven containers (list and to-do item, toggle, callout, quote, table cell, cue notes and prompt, mind map, homework, another embed), each with four hostile values as address and title: `javascript:`, `file:`, control characters with a right-to-left override, and an HTML tag. All were loaded, found and offered back unchanged.

## Run here

| Command | Result |
|---|---|
| `cargo test -p tabula-notes` | 47 passed |
| `cargo test -p tabula-desktop --lib -- commands::tests::notes` | 22 passed, 2 ignored (a helper process and a measurement, both older) |
| `cargo test -p tabula-store --test store -- index searches` | 5 passed |
| `cargo clippy -p tabula-desktop -p tabula-notes --all-targets -- -D warnings` | clean |
| `cargo fmt --all -- --check` | clean |

## Small points, none blocks the commit

1. `crates/tabula-notes/src/tests/editor_only.rs`, `an_embed_has_four_attributes_and_no_content`: the test checks no content, and the Rust check accepts it. Drop "and_no_content" from the name.
2. `crates/tabula-notes/src/tests.rs`, `a_swallowed_embed_and_a_caption_are_offered_back`: hostile values are tested only for the check, not for search and recovery. Using one with control characters and a right-to-left override here would keep what the probe showed.
3. For N14: the title rule "without control and text-direction characters" binds the editor only. A value from outside reaches search results and the "Recovered" list with them, so whoever draws those must isolate the direction of the text, as for any note text.
4. Two older limits now also cover embeds and captions. `text_of_operations` (damaged operations) returns typed characters only, so an address or caption there is not offered. `lost_content` is not called by the app yet, so recovery after a merge is tested only in the crate.

## Not checked

The full set of four gates and the count of 520 tests were not run again. Removal from the index after deleting an embed was checked on the note's text, not through the app's search. No app was started.

---

# Stored dimensions, 2027-01-01

Reviewed: the uncommitted change in `docs` on top of `c4e9eba`: `pixelWidth` and `pixelHeight` of the attachment record in DATA_MODEL, SYNC_CONTRACT, EDITOR, EDITOR_SCHEMA and PLAN. Text only: the table `attachments` and its code do not exist yet.

## Verdict: PASS

**The documents may be committed.** No blocking finding.

| Question | Result |
|---|---|
| Every place | Consistent: record fields and rules, copy record, sync declaration, freeze list, its amendment note and the effects table (DATA_MODEL §3.6, §3.7c, §10); server columns and fixture F13 (SYNC_CONTRACT); placeholder rule and test row (EDITOR); implementer list (EDITOR_SCHEMA §6); N12 (PLAN) |
| Block schema | Stays 1, rightly: the fields are on a record, not on a block. `cargo test -p tabula-notes the_list_is_the_specification` passes |
| Phones | They never get an attachment record: it is not in the mobile document, and a task's attachment keeps its mobile form. So the phones have nothing to keep or pass on |
| Who checks | Rust reads the size from the file and writes the record, not the editor. A lone or out-of-range value from outside counts as absent for display and stays stored |
| Disagrees with the file | Stated: the real size is used once the file is here; the record is not corrected |
| Merge | Stated: set once, immutable, union by ID. A copy has a derived ID and takes the values of a record that cannot change, so two devices make the same one. A restore brings back the stored row; it does not read the file again |

## Small points, for N12; none blocks the commit

1. **Say that Rust refuses to write one value alone or one outside the range.** "Both or neither" implies it for the own device; a test of the store should prove it.
2. **The server columns must have no `CHECK` on range or pairing.** Otherwise "the stored value stays" fails there, and the item is refused. A value that is not a whole number, or does not fit the column, has no rule yet: treat it as absent.
3. **Limit the height of the placeholder.** 1 × 100,000 is allowed; at the full column it would be tens of millions of pixels high. Proposal: beyond a set ratio, use 16:9.
4. A picture above 100 megapixels is shown as a card (EDITOR §2.5), so its placeholder should have the size of the card too. The two values now tell this before the file arrives.
5. Reading the size of a video in Rust means reading an untrusted container file. Choose the reader in N12 with limits on bytes and time; any failure means "absent".

## Not checked

No code for this exists, so nothing but the schema test ran.
