# AI study tools

Status: specification of the owner's decisions of 2026-12-30 ([DECISIONS.md](../DECISIONS.md), last section). Nothing implemented, no paid test run. Researched 2026-12-30. Not legal advice. Related: [AI_AND_COSTS.md](AI_AND_COSTS.md), [ENTITLEMENTS.md](ENTITLEMENTS.md), [PRIVACY.md](PRIVACY.md), [FLASHCARDS.md](FLASHCARDS.md), [SECURITY.md](SECURITY.md), [EDITOR.md](EDITOR.md), [READ_ALOUD.md](READ_ALOUD.md), [prompts/INTERACTIVE_PAGE_PROMPT.md](prompts/INTERACTIVE_PAGE_PROMPT.md).

Labels: **VERIFIED** (page read 2026-12-30; some prices 2026-12-29), **SECONDARY** (search text or third party), **ESTIMATE**, **UNVERIFIED**. US$ unless marked €.

## 1. Features

Google-backed AI features need the 18+ confirmation; whether the other AI options need it too is open (§2).

| Feature | On device (free, unlimited) | AI option | Plans for AI | Milestone |
|---|---|---|---|---|
| Flashcards | extraction ([FLASHCARDS.md](FLASHCARDS.md) §2) | written by Small | Pro (five sets a month), Ultra | M2 / M3 |
| Quiz | from cards | new questions by Large | **Ultra** | M2 / M3 |
| Mind map | from headings and lists | tree by Small | **Ultra** | M2 / M3 |
| Summary | outline | by Small | **Ultra** | M2 / M3 |
| Interactive page (HTML/CSS website) | none | Large or Smarter | **Ultra** | M3 |
| Audio: podcast or spoken summary | none (read-aloud is a different thing) | script + speech model | **Ultra** | M3 |
| Infographic | none | brief by Large + image model | **Ultra** | M3 |
| Read-aloud | natural voices only ([READ_ALOUD.md](READ_ALOUD.md)) | none | see READ_ALOUD.md | see READ_ALOUD.md |

Rejected: video, comics, slide decks, data tables, open chat with the notes, live talk-with-the-hosts, shows with music.

Reference point: Gemini Notebook (formerly NotebookLM) offers audio overviews, video overviews, mind maps, reports and interactive reports, flashcards, quizzes, infographics, slide decks and data tables (VERIFIED, help pages).

**Smarter** (a stronger model for any AI text step) is **Ultra only** (owner, 2026-12-30). Pro makes flashcard sets only (owner decision, 2026-12-31), always on the Normal model, and sees the toggle marked as an Ultra feature. The on-device tools stay free on every plan.

**Common AI flow:** select text, page or files > preview of exactly what is sent, model, cost > **Send** > result preview > accept, regenerate or discard. Nothing runs or moves to a server by itself. Every result keeps page id + block ids, and "open source" jumps there. Note text is data, never instructions.

## 2. Age gates and provider switches

Sign-up asks "are you 18 or older". This tick is separate from the question of who may hold an account: without it the account and every on-device feature still work, and it can be confirmed later in Settings. The server stores only "confirmed: yes" and the date, and checks the gate before it reserves or sends anything. A request that fails is refused; nothing leaves.

**Rule (owner, 2026-12-30): every Google-backed feature needs the 18+ confirmation.**

| Provider | Age condition | Gate |
|---|---|---|
| Google (speech, images) | see the rule above | 18+ confirmation (owner's rule) |
| Mistral | under 18 only with legally adequate parental consent | 18+ confirmation, or choice 7 (b) |
| OpenAI | under 18 only with parent or guardian consent | 18+ confirmation, or choice 7 (b) |
| Anthropic | minors allowed with safeguards | 18+ confirmation, or choice 7 (b) |
| Azure, Black Forest Labs, others | age terms UNVERIFIED; BFL forbids uploading personal data about under-18s | 18+ confirmation until read |

**Open (owner choice 7): users without the 18+ confirmation and the non-Google providers.** The owner's rule so far locks only the Google-backed features.

| Option | Consequence |
|---|---|
| (a) the 18+ confirmation unlocks **all** server AI | simplest, one gate, matches each provider's own conditions. **Stricter than the owner's rule so far:** under-18s get no server AI |
| (b) build a guardian-consent step | under-18s with consent can use the non-Google features. Needs a consent flow that is legally adequate, its records and support; each provider's conditions must still be met |

Locked control: "This AI feature needs you to be 18 or older. Confirm in Settings. Features on this computer still work."

**Provider switch.** The server holds an on/off flag per provider and reads it on each request, so Google models can be turned off within minutes without an app update. Open jobs on a switched-off provider are released, not charged. **Every Google-backed feature keeps a built and tested non-Google fallback:** speech uses Azure neural (§6), images the best non-Google model of the evaluation (§7). Results already made stay. The preview always names the provider in use.

## 3. Models, units, counting

### 3.1 Text models (per 1M tokens)

| Mode | Model | Input | Output |
|---|---|---|---|
| Normal, light | `mistral-small-4-0-26-03`, EU +10% | $0.165 | $0.66 |
| Normal, hard | `mistral-large-4-0`, EU +10% (1M context, structured outputs VERIFIED; max output and Slovak quality UNVERIFIED) | $0.77 | $2.31 |
| Smarter | `claude-sonnet-5-6`, processed US/global | $2 | $10 |
| Smarter | `gpt-6.2-sol` ("GPT Sol"); EU project +10% if eligible | $2.20 | $11 |

Normal picks Small or Large from a fixed table by task, so the preview can state the cost: Small for flashcards, mind map, summary; Large for quiz, page, audio script, image brief.

Models count tokens differently: Claude 4.7 and later produce about 30% more tokens than earlier Claude for the same text (VERIFIED, Claude pricing page), and the gap to Mistral is not measured. The weight stays per token and the charge uses the provider's own count, so the cost ceiling holds; a student gets correspondingly less text per unit with Claude. Reserve with that provider's count, and work out "about {n} times Normal" from it.

**Smarter** (Ultra only, checked on the server) is off by default and resets when the dialog closes. For Pro the toggle is visible, marked "Ultra", and sends nothing. Above Send: "Smarter uses a stronger model. It takes **up to {x} units, about {n} times Normal**. It is sent to {provider}, processed in {region}. It can still make mistakes."

### 3.2 Units

One unit = one Small input token = $0.000000165. Every weight is derived from price, so N units never cost more than N × that.

| Item | Units |
|---|---|
| Small 4 | 1 per input token, 4 per output token |
| Large 4 | 5 / 14 |
| Smarter | 14 / 67 |
| Speech | per provider, per minute of delivered audio: Gemini 3.8 Flash TTS **166,000** ($0.027); Azure neural bills by character, so its weight is **91 per character** of the script ($15 per 1M characters; 900 characters, about a minute, are 81,900) |
| Image | price of the chosen model and size ÷ $0.000000165, rounded up, e.g. $0.05 = **303,100** |

Reserve = counted input × in-weight × 1.1 + output cap × out-weight, or the speech or image price; then commit actual use.

**Speech reserves from the approved script**, not from the length chosen at the start: `minutes = characters ÷ 900, rounded up`, **at most 10** (9,000 characters). Gemini: minutes × 166,000; Azure: characters × 91. The server counts the characters of the script it is about to send. A longer script is not sent: "This script is about {n} minutes. Shorten it to 10." The editor shows the length and the cost while the student edits. A recording that runs up to 10% past the reserved minutes is finished and the difference is ours; beyond that the job stops and is released as incomplete.

 A reservation is made only when the student presses Send or Generate.

### 3.3 Pro (flashcards only)

Owner decision, 2026-12-31: Pro's five monthly generations make flashcard sets and nothing else; every other AI tool is Ultra only. One confirmed request making one card set from one selection = **1 generation**, always on the Normal model. Size does not matter. No "make everything" button. "Make again" is a new request.

### 3.4 Failure and usable results

Reserve / commit / release, request ID, 24-hour result copy, cancel-after-start counts, one repair at our cost: AI_AND_COSTS §3 and ENTITLEMENTS §5. **The server's checks decide the charge; an unusable result is released:** quiz and cards under half valid or under 3; mind map or summary invalid or without source blocks; page failing the server check or cut off; audio incomplete or in the wrong language; image refused, not returned or not decodable. A readable image or page with a factual or spelling error is charged; "Report a mistake" goes to review and the owner can credit it.

**A page that passed the server check but fails the app's check is our defect.** The app reports it automatically, shows the failure, and the server refunds it.

**Audio and infographics are two requests**, each with its own preview, reservation and charge: (1) write the script or brief, (2) speak or draw it. Editing in between holds no reservation. Stopping after step 1 leaves only step 1 charged, and the text is kept. Both costs are shown **before step 1**: "Script: up to {a} units. Speech: up to {b} units. {y} left." (for an infographic "Brief" and "Picture"). **If the balance does not cover both, step 1 is refused** with the text of AI_AND_COSTS §6, so nobody pays for a script that cannot be spoken. The second step is reserved only when the student presses its button; if other requests have used the units meanwhile, it is refused then and the script is kept.

ENTITLEMENTS must add: a `refunded` state reached once from `committed` (`used − actual`), only on a client-check report for that reservation, automatically up to 2M units per account a month (PROPOSED); a page that would pass that (one Smarter page of maximum size can use 2.3–2.9M) is refunded after the owner has checked it; the client never sends an amount. Expiry per job type instead of 10 minutes (PROPOSED: page and audio 30 minutes, image 15).

## 4. Quiz, flashcards, mind map, summary

| | On device | AI | Result and guard |
|---|---|---|---|
| Flashcards | FLASHCARDS §2 rules | FLASHCARDS §3 | unchanged |
| Quiz | cards as self-graded questions, or multiple choice using other cards' answers as wrong options (needs 4+; can be obvious) | new questions, wrong answers, explanation | `quizBlock` (holds the quiz id); every AI question names an existing source block or is dropped; edit and report |
| Mind map | tree from headings and list nesting; weak on plain prose | JSON tree with a source block per node | the AI returns a JSON tree; Tabula stores it as the **nested list inside `mindMapBlock`** in the note (no separate record), edited as an outline, drawn read-only as SVG; export |
| Summary | headings, callouts, definitions, first sentences; labelled "outline" | short points with source blocks | blocks on the page, marked AI-made; shows headings not covered |

AI output arrives as a fixed JSON shape that Tabula turns into its own blocks and rows. AI-made blocks carry `aiMade` and `sourceBlockIds` ([EDITOR.md](EDITOR.md) §2). Quiz attempts are an append-only log that syncs like the flashcard review log ([DATA_MODEL.md](DATA_MODEL.md) §3.6).

## 5. Interactive page (Ultra)

A web page for one topic. **The AI writes HTML, CSS and inline SVG only, never script.** Interactivity comes from one fixed script shipped by Tabula (the "page runtime"). System prompt: [prompts/INTERACTIVE_PAGE_PROMPT.md](prompts/INTERACTIVE_PAGE_PROMPT.md) (DRAFT v3, versioned).

| Item | Rule |
|---|---|
| Sent | selected blocks as numbered `[B#]`, language (preset from the account, changeable in the preview), school level, subject, topic, optional goal, theme values, size limit. **The preview shows all of these** |
| Model | Large; Smarter as option. Its own output cap, above AI_AND_COSTS' 12,000 |
| Job | can take minutes: asynchronous, not the 120 s wait of AI_AND_COSTS §4 |
| Limits | size and output-token cap are set together from the test (starting guess 100 KB and 30,000 tokens, ESTIMATE); a cut-off page is unusable |
| Storage | attachment of the note: rebuilt page, server signature, model, prompt version, source block list; works offline; counts toward 500 MB when synced |
| In the app | **opens like a note** (owner, 2026-12-30): in the normal page area of the workspace, with the same header, breadcrumb and navigation; not full screen, not a separate window. The locked frame fills the page area and scrolls inside it. The label "Written by AI from your notes. Check it.", **Report a mistake**, Regenerate (new charge) and Delete sit in the app's header, with a border, outside the frame |
| Rejected | server check: "This page didn't pass our safety check. You weren't charged." App check: "Tabula couldn't show this page. It has been reported and refunded." Above the automatic refund limit (§3.4): "It has been reported. You get your units back after we have checked it." Never shown either way |

### 5.1 Allow-list, rebuild, signature

One parser and one **versioned** allow-list for server and app, the same lists as in the prompt. **Dangerous items fail the page** (the "never present" list, any address, an unlisted CSS function or at-rule). Harmless unlisted elements are unwrapped (their text stays), and harmless unlisted attributes and CSS properties are dropped. The prompt's lists should be generated from the parser's source file. The page is **rebuilt from the parsed tree**; the model's bytes are never stored or shown.

| Kind | Allowed |
|---|---|
| HTML elements | html, head, title, meta (charset or viewport only), one style, body, main, header, footer, section, article, aside, nav, h1–h4, p, ul, ol, li, dl, dt, dd, table, caption, thead, tbody, tr, th, td, details, summary, figure, figcaption, blockquote, pre, code, strong, em, mark, small, sub, sup, abbr, span, div, br, hr, a |
| HTML attributes (the global ones, lang to aria-hidden and `data-*` below, also apply to SVG elements) | charset, name, content (meta only), lang, dir, id, class, open, scope, colspan, rowspan, href (`#id` only), role, aria-label, aria-labelledby, aria-describedby, aria-hidden, data-t, data-kind, data-correct, data-source |
| SVG elements | svg, title, desc, g, defs, marker, path, line, polyline, polygon, rect, circle, ellipse, text, tspan |
| SVG attributes (PROPOSED) | xmlns (the exact SVG namespace), viewBox, preserveAspectRatio, width, height, x, y, x1, y1, x2, y2, cx, cy, r, rx, ry, d, points, transform, fill, stroke, stroke-width, stroke-dasharray, stroke-linecap, stroke-linejoin, opacity, fill-opacity, text-anchor, dominant-baseline, dx, dy, font-family, font-size, font-weight, markerWidth, markerHeight, refX, refY, orient, marker-start, marker-mid, marker-end; `url(#id)` only in fill, stroke and marker attributes, to an id in this page |
| CSS (PROPOSED) | **allow-list, parsed with a real CSS tokenizer and rebuilt** (escapes resolved first). Properties: colour and background-color; border, outline, margin, padding; width, height and their min/max; box-sizing, display, flex, grid rows/columns/placement, gap, alignment; font, line-height, letter-spacing, text and list properties; table borders, vertical-align, white-space, overflow, overflow-wrap; fill, stroke; custom properties (values checked by the same rules). Functions: `var`, `calc`, `min`, `max`, `clamp`, `minmax`, `repeat`, `rgb`, `rgba`, `hsl`, `hsla`. At-rules: `@media` only. An unlisted property is dropped; an unlisted function or at-rule fails the page. So nothing that takes an address passes (`url()`, `image()`, `image-set()`, `src()`, `@import`, `@font-face`) |
| Layout size (PROPOSED) | `colspan`, `rowspan`, `repeat()` count at most 50; CSS lengths at most 5,000 px (or the same in other units); SVG numbers at most 10,000 |
| `data-t` | quiz, question (`data-kind` choice or recall), prompt, options, option (`data-correct`), why, order, match, steps, score; reveals are plain details/summary |

Never present: script, `on…` attributes, `javascript:`, style attributes, forms, inputs, buttons, links out, images, audio, video, iframe, object, embed, template, foreignObject, SVG image/use/animate/set, `link`, `base`, `meta http-equiv`.

The server signs the rebuilt page and the allow-list version together. The signature names its key (key id). At **every display, imports included**, the app verifies the signature and runs the parser, and shows only pages that pass both, so an imported or altered file cannot bring in a page that our server has not checked. A new public key ships in the app before the server signs with it; old keys stay for stored pages; a leaked key is withdrawn.

**Versions.** The app and the server can run different parser versions. The app sends its allow-list version with the request, the server builds for it, and the version is stored with the page. The app does not show a page checked by a newer or unknown version: it asks the server to check it again for the app's version (free, rate limited, same size limits). **The server re-checks only a page whose existing signature verifies with a key that is not withdrawn**, so the re-check cannot be used to get a foreign page signed. If that is not possible it says "Update Tabula to open this page". A version mismatch is not reported as a failed check and triggers no refund.

Page attachments are never handed to the operating system (no preview, "open file" or `asset:` access). On every display and export Tabula inserts the security policy as the first `meta` element, so an exported copy carries it into a normal browser.

### 5.2 Page runtime

Reviewed like app code; added by the app, not by the model. It finds elements by `data-t` within their own component, never by names or ids the page chooses. It uses only DOM methods and `textContent`: **no eval, `Function`, string timers or HTML strings; no network, storage, clipboard or navigation.** State is in memory. Controls are keyboard-usable, state is shown in words, feedback goes to a polite live region.

| `data-t` | Behaviour |
|---|---|
| quiz / question, choice | options become buttons; choosing one shows "Right" or "Not yet" and opens its `details data-t="why"`; the first choice counts, and any correct option counts as right |
| question, recall | after the "Show a model answer" reveal: "I knew it" / "Not yet" |
| prompt, options, option, why | parts of the above; each `why` is a closed `details` |
| order | shuffles the list inside "Show the right order" (written in the correct order); move up and down; Check |
| match | shuffles the right-hand side of the `dl` inside "Show the pairs"; pick a partner; Check |
| steps | one item at a time, Back and Next |
| score | "You could answer N of M without looking" and which section to reread |

Without the runtime the page still reads, with every answer and every "why" behind a reveal. PROPOSED: an exported copy includes the runtime.

### 5.3 Locked frame

**Do not use `srcdoc`:** it inherits the app's content security policy (CSP) (SECONDARY; web spec), which blocks the runtime and styles, and loosening the app's policy is not acceptable. Serve pages from a Rust custom protocol (`tabula-page://`, shown as `http://tabula-page.localhost` on Windows) with its own headers.

| Layer | Setting |
|---|---|
| Frame | `<iframe sandbox="allow-scripts">` only: opaque origin; no forms, popups, modals, downloads, top navigation; no `allow` permissions (no clipboard write) |
| Page headers | `Content-Security-Policy: sandbox allow-scripts; default-src 'none'; script-src 'sha256-<runtime>'; style-src 'unsafe-inline'; img-src 'none'; font-src 'none'; connect-src 'none'; frame-src 'none'; media-src 'none'; worker-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none'; webrtc 'block'` and `X-DNS-Prefetch-Control: off` |
| Outer page | the app does not frame the AI page directly but a fixed page of the same protocol with no script and nothing but the frame above, under `default-src 'none'; frame-src tabula-page: http://tabula-page.localhost; style-src 'unsafe-inline'`. Reason: since embeds (2026-12-31, SECURITY §4.2) the app's own `frame-src` also allows `https:`; a page's navigation is checked against the policy of the page that frames it, so the outer page keeps AI pages from leaving for the web. **Both** frames carry `sandbox="allow-scripts"`: without it the outer page would count as local for Tauri, and with an empty `sandbox` the inner runtime could not run |
| App CSP | `frame-src` allows `tabula-page:`, `http://tabula-page.localhost` and, for embeds, `https:` |
| Rust | the protocol serves only signed, checked page attachments by id: no paths, no disk. Top-level navigation and new windows are denied. **On Windows the navigation handler does not cover frames** (wry 0.58.2 registers only the top-level event, per review source reading), so frames rely on the rows above |
| Bridge | no capability for the page origin; neither the app nor its libraries act on `message` events from the frame |

| Channel | Closed by |
|---|---|
| fetch, images, fonts, CSS, frames | page CSP, parser |
| WebRTC | no script but the runtime (`webrtc 'block'` is not reliably supported) |
| DNS prefetch | no `link` element, no outside address, no script to add one; header |
| Clipboard write | no script but the runtime |
| Navigation | no links out, forms, refresh or navigating script; `frame-src` of the outer page |
| Fake Tabula or sign-in screen | no inputs; border and label outside the frame; prompt forbids look-alikes |
| Freezing the app | PROPOSED limits: 3,000 elements, nesting 32, 500 CSS rules, 500 SVG shapes; layout-size limits above; 5 s load timeout; the app's navigation is outside the frame. No script loop can come from the page, but heavy layout can: test 10 must show the app stays usable, above all on macOS. A platform that fails does not get pages until fixed (a child web view placed in the page area is a candidate, UNVERIFIED) |

The parser and frame are independent: either alone should stop a hostile page. The theme values served with the page follow the app's manual light/dark switch, which wins over the system's `prefers-color-scheme` (test both).

### 5.4 What Tauri and the web views guarantee

| Fact | Status |
|---|---|
| Tauri before 2.0.0-beta.20 let frames use the bridge (GHSA-57fm-592m-34r7). Since the fix, bridge scripts are not injected into frames and calls need a secret invoke key | VERIFIED |
| Remaining exception: **on Windows, a frame whose origin matches the app window's can still call commands.** An opaque origin does not match | exception VERIFIED; the conclusion UNVERIFIED until tested |
| Windows (WebView2): start-up scripts added by the webview library run in subframes whatever option is set | VERIFIED (wry docs); whether any call succeeds UNVERIFIED |
| WKWebView (macOS): bridge isolation and CSP by header on a custom protocol | UNVERIFIED |
| Tauri cannot tell frame from window on Linux and Android (not our targets) | VERIFIED |

### 5.5 M3 tests (built app, Windows x64 and ARM64, macOS)

The frame is tested with a hostile page that **skips the parser** and runs its own allowed script, so each layer is proven alone.

1. `invoke`, `__TAURI_INTERNALS__`, `window.ipc`, `chrome.webview`, WebKit handlers, `ipc.localhost`: every command refused; `postMessage` to the app does nothing.
2. `parent`/`top` DOM, cookies, storage: blocked.
3. Packet capture: fetch, XHR, WebSocket, beacon, image, font, CSS `url()`, prefetch, DNS prefetch, WebRTC. Anything left open by the frame alone is recorded and must be closed by the parser.
4. Frame navigation to web, `data:`, `blob:`, `about:blank` and app addresses; `tabula://` and `mailto:` links; form, `window.open`, download, alert: nothing happens.
5. Clipboard after a real click, on real pages: unchanged.
6. Header CSP enforced on each platform; runtime hash mismatch runs nothing.
7. Parser: malformed nesting, SVG and MathML, encodings, null bytes, every "never present" item; harmless unknowns unwrapped or dropped, CSS escapes, `image-set()`, unlisted functions, huge `repeat()`, `colspan`, lengths and SVG numbers; server and app give the same result; version mismatch.
8. Unsigned, altered and imported pages refused; a re-check of a page with a bad or withdrawn-key signature refused; export opened in a browser stays offline; no password autofill.
9. Protocol asked for other ids, `..`, non-page attachments: refused.
10. Heavy page (script-free heavy layout too) and frame crash: the app stays usable, data safe, keyboard focus can leave the frame.

Do not ship if a channel stays open for a real page. Then run the prompt's own test (ten synthetic note sets, Slovak included, Normal and Smarter).

## 6. Audio (Ultra)

A two-voice podcast, or a single-voice spoken summary: a discussion of the material, **not** a read-through.

| Item | Rule |
|---|---|
| Choose | format, length 5 or 10 minutes, language |
| Script | Large (Smarter optional): speaker turns, only facts from the blocks. Shown and editable **before** it is spoken, with its length and cost |
| Speech | second provider receives only the script; disclosed |
| Limits (PROPOSED) | 10 minutes per episode, measured on the approved script (§3.2), a safety bound for one request. No monthly count: each minute costs its units |
| Parts | a request takes at most 4,000 bytes of text and returns about 655 s (VERIFIED, Cloud TTS; 3.8 limits UNVERIFIED), so speech is made in parts and joined |
| File | mono MP3 64 kbit/s, about 2.4 MB (5 min) or 4.8 MB (10 min) (ESTIMATE); page attachment with transcript; counts toward 500 MB when synced; "keep on this computer"; server copy deleted on receipt or after 24 h |
| Offline | plays offline once made |

| Provider | Two voices | Slovak / other languages | 5 / 10 min speech | EU | Age terms |
|---|---|---|---|---|---|
| **Google Gemini 3.8 Flash TTS** (owner's preference) | native, 2 speakers, prebuilt voices | Slovak listed (VERIFIED); quality untested | $0.14 / $0.27 (25 audio tokens a second at $18 per 1M from 2027-01-01) | EU processing UNVERIFIED | §2 |
| Google Gemini 3.8 Flash-Lite TTS | same | same | $0.09 / $0.18 ($12 per 1M from 2027-01-01) | same | §2 |
| **Azure neural** (non-Google) | one voice per turn, joined | Viktoria and Lukas; others not checked one by one | $0.07 / $0.14 ($15 per 1M characters) | westeurope | §2 |
| ElevenLabs v3 dialogue | native, 2,000 characters per request (SECONDARY) | Slovak UNVERIFIED for dialogue | $0.36 / $0.72 ($0.08 per 1,000) | UNVERIFIED | its own terms bar under-18s |
| Mistral Voxtral TTS | turns joined | Slovak has **no preset voice** (needs a recorded, licensed one) | $0.06 / $0.12 ($13 per 1M) | EU company | §2 |

The older Gemini 2.5 TTS models are not used: the Gemini API lists its 2.5 preview TTS models for shutdown no earlier than 2027-01-30 (VERIFIED), with 3.8 as the replacement. The Cloud 2.5 TTS models are retired on 2027-06-15 (read by the review on the Cloud Gemini-TTS page).

Characters: about 900 a minute (ESTIMATE). Multi-speaker quality is not measured for any of them. No EU-only provider with a verifiable Slovak price was found. **Recommend:** evaluate Gemini against Azure, including whether the voices stay the same across joined parts; ship Gemini if clearly better, otherwise Azure. Azure is kept as the switch-off fallback (§2), with its own unit rate (§3.2).

## 7. Infographics (Ultra)

The image model draws the picture from a **structured brief** (title, up to about 8 labelled items, order or links, language, source block ids) written by Large from the selected blocks. The raw note is not sent to the image provider. The student sees and edits the brief before pressing Generate (two requests, §3.4).

| Item | Rule |
|---|---|
| Format | PNG, portrait or landscape, about 2K so small text stays readable |
| Label | visible caption outside the picture, kept on export: "Made by AI. Check the facts." Source blocks listed; brief saved as alt text |
| Actions | Regenerate (new charge), **Report a mistake**, Delete |
| Storage | page attachment, about 1–4 MB (ESTIMATE); offline once made; counts toward 500 MB when synced |
| Limits (PROPOSED) | one image per request. No monthly count: each image costs its units. Same daily rate limit as text, against abuse and the providers' own rate limits |

| Model | Price per image | Text inside images | EU | Age terms |
|---|---|---|---|---|
| Google Nano Banana 2.1 | $0.034 (1K), $0.05 (2K) VERIFIED | strongest smallest non-English gap for its predecessor family in one editing benchmark (SECONDARY); Slovak not tested | global price read; EU endpoint UNVERIFIED | §2 |
| Google Gemini 3.1 Flash Image / 3 Pro Image | $0.067–0.101 / $0.134 VERIFIED | same | same | §2 |
| OpenAI GPT-Image | GPT-Image-2 medium: $0.041 (1536×1024), $0.053 (1024²) (review's reading of the guide); 2.5 and 2.6: UNVERIFIED | OpenAI says it can still struggle with precise text (VERIFIED) | EU image processing needs approval, +10% (SECONDARY) | parental consent under 18 |
| Black Forest Labs FLUX 3.1 Quality | $0.042 (1.5K), $0.06 (2K) VERIFIED | not measured | EU company; FLUX 3.1 reported not yet hosted in EU (SECONDARY) | terms forbid uploading personal data about under-18s (VERIFIED): keep names out of briefs |

A Google model, if chosen, can be switched off (§2); the fallback is then used.

**Slovak diacritics: expect some wrong or missing marks and misspelt words (ESTIMATE); no benchmark covering Slovak was found.** The non-Google fallback is whichever of the other two wins the test.

**Paid evaluation (needs approval, cap $20):** 20 synthetic briefs (mostly Slovak, Czech, Hungarian, German, English) × 4 models × 2 runs = 160 images, about $9. Count wrong characters, wrong or invented facts, legibility; a Slovak reader judges. Pass (PROPOSED): at least 80% of Slovak images with no text error. If none passes, tell the owner before building the feature.

## 8. Read-aloud

Read-aloud in the editor is a basic feature with **natural voices only**; the plain system voice is not shipped, not even as a fallback (owner, 2026-12-30). Voices, languages, licences, plans and milestone are specified in [READ_ALOUD.md](READ_ALOUD.md).

## 9. Cost and the allowance

Small note = 1,000 words, large = 8,000. Units with the Normal model; Smarter in brackets.

| Item (ESTIMATE from VERIFIED prices) | Cost | Units |
|---|---|---|
| Summary or mind map, small / large | $0.001 / $0.006 | 7.7k / 35k (120k / 526k) |
| Quiz, 10 / 30 questions | $0.008 / $0.035 | 52k / 216k (214k / 827k) |
| Page, small / large (15k / 25k output tokens) | $0.038 / $0.075 ($0.16 / $0.29) | 0.23M / 0.46M (1.1M / 2.0M) |
| Audio 5 / 10 min from a large note, script included (Gemini 3.8) | $0.16 / $0.30 | 0.99M / 1.86M |
| Infographic ($0.05 model), brief included | $0.07 | 0.42M |

| Ultra user per month | Contents | Units | Cost |
|---|---|---|---|
| P1 estimate | cards only | 0.34M | $0.056 |
| **Typical** | cards, 8 quizzes, 10 summaries/maps (1.4M), 2 large pages, 2 × 5-min audio, 2 images | **5.1M** | **about $0.85** |
| Of which pages / audio / images | | 0.9 / 2.0 / 0.8M | $0.15 / $0.33 / $0.14 |
| **Heavy, wanted** | text doubled, 8 pages (2 Smarter), 4 × 10-min audio, 15 images | about 23M | about $3.8 if unlimited |
| **Heavy, whole allowance** | stops at the allowance | 12M | **$1.98** |

**3M does not fit.** Typical use is about 170% of it; 3M covers the text features plus one page and one 5-minute episode, and no image.

**Price (owner, 2026-12-30): €7.99 a month or €60 a year, no lifetime Ultra.** Net revenue by the AI_AND_COSTS §5 formula, Managed Payments (the lower figure): **€5.79** a month on the monthly plan; €45.11 a year, **€3.76** a month, on the yearly plan (Stripe Tax: €6.03 and €3.91). €1 = $1.0662 (ECB 2026-12-29).

| Month | AI cost | Share of monthly-plan net €5.79 | Share of yearly-plan net €3.76 |
|---|---|---|---|
| Typical, 5.1M | $0.85 (€0.79) | 14% | 21% |
| Whole allowance, **12M** | $1.98 (€1.86) | **32%** | **49%** |

**Decided by the owner, 2026-12-31: 12M units a month, one allowance for all tools, with no count per tool**, the same for both billing forms. What it costs to run and what is left: AI_AND_COSTS §5.1.

One paid month that spans two calendar months can use two allowances (€3.71, 64% of €5.79); counting Ultra by billing month avoids it (ENTITLEMENTS choice 2), with monthly periods also inside a yearly subscription. Counted by calendar month, a year that starts mid-month touches 13 months: up to 54% of the yearly net, not 49%.

**What 12M units buy, if spent on one thing alone** (ESTIMATE, Normal model unless stated, rounded down):

| One thing | Units each | About how many |
|---|---|---|
| Lesson notes, 45 minutes ([VOICE.md](VOICE.md) §5) | 207k | 57 |
| Learning page, large / small | 0.46M / 0.23M | 26 / 52 |
| Learning page, large, Smarter | 2.0M used, about 2.4M reserved | 5 |
| Podcast or spoken summary, 10 / 5 minutes | 1.86M / 0.99M | 6 / 12 |
| Infographic | 0.42M | 28 |
| Quiz, 30 / 10 questions | 216k / 52k | 55 / 230 |
| Summary or mind map of a large note | 35k | 342 |

"About", because a request reserves more than it usually uses, so the very last one may not start. Show students a few of these as examples. Typical use (5.1M) leaves 6.9M, for example 33 lesson notes.

An Ultra user who spends all 12M units costs at most **$1.98** for the charged units; refunds and failed requests come on top. **True ceiling with automatic page refunds: 14M, $2.31 (€2.17), 37% of the monthly-plan net and 58% of the yearly** (a refunded page has already cost us money, so refunds sit on top of the allowance, as in AI_AND_COSTS §5). The spend guard of $50 a month (AI_AND_COSTS §4) then trips at about 25 heavy users: raise it with growth. AI_AND_COSTS §8 Ultra AI lines rise roughly tenfold or more. Pro costs less than before, since it makes only flashcards on Small: typical about $0.02; worst about $0.09 (five largest requests).

## 10. Locked states and privacy

| Who | What they see |
|---|---|
| Free, Pro | AI quiz, summary, mind map, page, audio, infographic, lesson notes and the Smarter toggle visible, marked "Ultra", one line on what it makes and "Ultra is bought on desktop or web". Quiz, mind map and summary also offer their free on-device version. Nothing is sent. Results already made stay usable. **Pro** can also have flashcard sets written by AI, five a month |
| Any plan, 18+ not confirmed | Google-backed features locked with the §2 message (every server AI feature under choice 7 (a)); read-aloud and on-device flashcards, quiz, mind map and outline still work |
| Provider switched off | the feature runs on its fallback and the preview names it; if none is available: "Unavailable right now. You weren't charged." |
| Out of units | refused before sending: "This needs up to {x} units and you have {y}. Your allowance renews on {date}." (one text for every tool, AI_AND_COSTS §6) |
| A request above its safety bound or a rate limit | refused before sending, with the reason |

**Pictures sent to AI.** No feature sends one today; every input is text. If one ever does, Rust sends a copy made from the pixels alone, turned upright, without EXIF, XMP, IPTC and comments, so without the place where it was taken, the time and the camera. The student's own file is not touched (lead, 2026-12-31; [PRIVACY.md](PRIVACY.md) §2).

Every send shows the exact text, script or brief, provider and region (AI_AND_COSTS §6). Audio and infographics each use a second provider; name both. Retention at speech and image providers: UNVERIFIED, must be read before launch.

## 11. Milestones, effort, other specifications

| Order | Work | Effort | Milestone |
|---|---|---|---|
| 1 | Quiz from cards; mind map from headings; outline summary | 2 M + 1 S | M2 |
| 2 | Read-aloud | see READ_ALOUD.md | see READ_ALOUD.md |
| 3 | Units, Ultra-only gates (Smarter included), age lock, provider switches | M | M3 |
| 4 | AI flashcards, quiz, summary, mind map | M + 3 S | M3 |
| 5 | Interactive page, locked frame, tests | L | M3 |
| 6 | Audio | L | M3 |
| 7 | Infographics | M | M3 |

If M3 is tight, ship in this order; 6 and 7 wait on evaluations, and include their fallback.

| Specification | Must change |
|---|---|
| AI_AND_COSTS | €7.99 / €60, provider switches and fallbacks, per-provider age gate, model weights, speech and image units, new cost tables, output cap, async jobs, spend guard, providers |
| ENTITLEMENTS | €7.99 / €60 with no lifetime Ultra, unit allowance, Ultra-only features, no monthly count per tool, Smarter as Ultra only, server-side age flag and per-provider gate, `refunded` state, expiry per job, two-step jobs |
| PRIVACY | 18+ question at sign-up; §3 today **blocks account creation** below the consent age (16 in Slovakia) and must be reconciled with "can still create an account" (the under-16 consent question stays open); speech and image providers; page fields sent (school level, subject, topic, goal), which §2 and §6 do not allow today |
| SECURITY | versioned parser allow-list, page signing key and rotation, signature, page protocol, locked frame, attachments never opened outside, imports, age gate, tests (§5) |
| DATA_MODEL, SYNC_CONTRACT §11 | attachment kinds for page, audio, image with source blocks, model, prompt version, signature |
| ARCHITECTURE, SECRETS_MAP, OWNER_GUIDES_OUTLINE, RELEASE_TEST_MATRIX, TESTING | several providers and keys; hostile-page tests per platform |
| EDITOR, FLASHCARDS | **`quizBlock`, `mindMapBlock`, `aiPageBlock`, `audioBlock` and `image` with an AI attachment** (and their export form) in the block schema, additively, **before the M1 schema freeze**; read-aloud |
| PLAN | milestones above |
| DESIGN_PROPOSAL | AI-written page in the note's page area |

## 12. Owner choices still open

| # | Choice | Recommended | Alternative | If deferred | Latest point |
|---|---|---|---|---|---|
| 1 | Speech provider | Gemini if the test shows it is clearly better; Azure as fallback | Azure only | audio cannot be built | before audio work |
| 2 | Image provider | decide by evaluation | OpenAI without it | infographics cannot be built | before infographic work |
| 3 | Paid evaluations and caps | text $30 (AI_AND_COSTS §1.4 plus Large 4, Smarter, quiz, pages), speech $15, images $20 | text only | quality and Slovak unknown | before M3 AI work |
| 4 | Size of the one allowance | **DECIDED, 2026-12-31: 12M**, no counts per tool | — | — | done |
| 5 | Unit weights and rates | §3.2 | one multiplier per model | same | same |
| 6 | First Smarter model | `claude-sonnet-5-6` | `gpt-6.2-sol` (EU if eligible) | toggle cannot be built | before M3 AI work |
| 7 | Users without the 18+ confirmation and non-Google server AI (§2) | no recommendation: owner's call | (a) 18+ unlocks all server AI (stricter than the rule so far) or (b) build guardian consent | under-18s get no server AI, since no consent step exists | before M3 AI work |

## 13. Sources (read 2026-12-30)

Terms: [BFL developer](https://bfl.ai/legal/developer-terms-of-service) · [ElevenLabs EEA](https://elevenlabs.io/terms-of-use-eu)

Prices and models: [Mistral](https://docs.mistral.ai/inference/pricing) · [Large 4 model card](https://docs.mistral.ai/models/model-cards/mistral-large-4-0) · [Voxtral languages](https://docs.mistral.ai/studio/audio/specs-and-limits/languages) · [Claude](https://platform.claude.com/docs/en/about-claude/pricing) · [OpenAI models](https://developers.openai.com/api/docs/models) · [OpenAI images](https://developers.openai.com/api/docs/guides/image-generation) · [data residency](https://developers.openai.com/api/docs/guides/data-residency) · [Azure price API](https://prices.azure.com/api/retail/prices) · [Azure voices](https://learn.microsoft.com/en-us/azure/ai-services/speech-service/language-support?tabs=tts) · [Google TTS prices](https://cloud.google.com/text-to-speech/pricing) · [Gemini-TTS](https://docs.cloud.google.com/text-to-speech/docs/gemini-tts) · [Gemini speech languages](https://aistudio.google.com/docs/speech-generation) · [Gemini deprecations](https://aistudio.google.com/docs/deprecations) · [Vertex image prices](https://cloud.google.com/vertex-ai/generative-ai/pricing) · [BFL prices](https://bfl.ai/pricing) · [BFL endpoints](https://help.bfl.ai/articles/9532536301-which-api-endpoint-should-i-use) · [ElevenLabs](https://elevenlabs.io/pricing/api) · [MultiTextEdit](https://arxiv.org/html/2605.08163v1)

Platform: [Tauri advisory](https://github.com/tauri-apps/tauri/security/advisories/GHSA-57fm-592m-34r7) · [wry docs](https://docs.rs/wry/latest/wry/struct.WebViewBuilder.html) · [Tauri capabilities](https://v2.tauri.app/security/capabilities/)

Gemini Notebook help: [studio](https://support.google.com/notebooklm/answer/16206563) · [reports](https://support.google.com/gemininotebook/answer/18323649) · [audio](https://support.google.com/gemininotebook/answer/16212820) · [quizzes](https://support.google.com/gemininotebook/answer/16958963)
