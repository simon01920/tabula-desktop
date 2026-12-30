# Design research: what was pulled, and the original plan

Status: **done.** The owner approved the visual direction on 2026-12-30; the result is [../DESIGN_SYSTEM.md](../DESIGN_SYSTEM.md). Section 0 says what really happened. Sections 1 to 6 are the P1 plan, kept as a record: **they are superseded and nothing in them is to be run.** Logs and images live in the git-ignored `design-refs/` folder and never enter the repository; this document describes them in words only.

## 0. What was actually pulled (2026-12-30)

Nothing was bought. No locked content was opened by going around a limit.

| Service | Pulled | What it gave us | Where it stands |
|---|---|---|---|
| Owner's own images | 10 files | the models themselves: a dark Notion subject page; Craft's library as cards and as a list; Craft's document with insert panel and block menu; Craft's sign-in card; a calendar week; a light home with a board | complete |
| **nicelydone** | 129 product screens (110 Craft, 10 Notion, 8 Notion Mail among the 128 stored images); no flows, no components | library, sheet with panel, tasks and agenda, menus, settings, empty states, three states of the sign-in card | **free allowance of 30 credits used up** |
| **Pixlpin** | one search with three questions, 24 results viewed as links; the second search met the limit | Notion's block, "turn into", colour and table menus; dark pages | **free allowance used up** |
| UILand | 190 screens and 34 flows as an index of links, 33 viewed; no images stored | Craft's onboarding in order (sign-in, code, name), calendars, study and flashcard screens of other products | the 3 full free searches used; single best matches still work |
| SaaSFrame | 101 screens and 12 flows (75 steps), 176 small images | onboarding and sign-in sequences, palettes, settings, date pickers | free trial over |
| Refcat | 8 screens, 2 flow records | the last screen of the Craft onboarding flow the owner chose; a dense calendar week. **Steps 1 to 12 of that flow are locked and were not seen** | free previews only |
| FasterUI | icon samples of three sets, open illustration sets, 4 token sets, marketing pages | the choice of Lucide; candidates for empty-state drawings, each with its licence | no limit met |
| VantaUI | notes on 30 items, no source | ideas for a countdown pill, tabs, onboarding | its terms allow study only: **no code or port of it may enter this repository** |
| Awwwards and one more inspiration server | nothing | – | not connected in the working session |
| **Banani** | **nothing: 0 of 12 credits** | – | **not used and stays unused** (owner, 2026-12-30: leave it, the concept screens already look good) |

Counts are as logged by the agents that pulled them; services other than nicelydone and SaaSFrame showed no cost or balance.

**What replaced Banani:** concept screens written by hand in HTML and CSS, our own work with invented school data, in light, dark and solid, at 1440 and 1024. The owner approved those.

**What we took** is structure and behaviour, described in our own words in [../UX_PRINCIPLES.md](../UX_PRINCIPLES.md), rules 19 to 24. No image, icon, text or colour table of another product was copied. For the sign-in card we took a general structure: a centred translucent card over a soft sky backdrop, one primary action, quiet secondary links. Its scene, icon and wording are Tabula's.

**Still without a good reference:** exams, grades and absences; the running-lesson countdown; quiz and review screens on a desktop; motion; the locked onboarding steps. They are designed from our own components, not blocked on more captures.

Owner rule (2026-12-29): the capture services are used for **web screens only** (Notion web, Craft web). No mobile screens. Every search carries a web-platform filter.

## 1. Access check (P0, no credits used)

*Superseded, kept as a record.*

| Service | Connection | What the integration can do | Balance | How it was checked |
|---|---|---|---|---|
| nicelydone.club MCP | **Working** | Search apps, screens, flows, components; screen and flow detail; collections | **UNKNOWN** | Only the free `test` echo was called. There is no balance tool, and searches may count toward usage, so none was run |
| Pixlpin | **Connected, untested** | Search screens and flows, get a screen or flow, "more like this" | **UNKNOWN** (the brief states two free screens) | Tool list only. No call was made, because any call may consume a free screen |
| Banani | **Connected, retrieve only** | Read the design currently selected in the Banani editor (HTML, CSS, tokens). **It cannot create or edit designs.** | **UNKNOWN** | One read call: it answered "No active flow. Open a project in Banani first." |

Consequences:
- **Balances must come from the owner** (account pages of the three services) before any spend. Until then every running balance below is "unknown".
- **Banani generation is done by the owner in the Banani app** with the prompts in §4. Afterwards the owner selects the result and the design is read through the integration. No design has been generated.

## 2. Capture shot list (web only)

*Superseded, kept as a record.*

Free research left these questions open ([../UX_PRINCIPLES.md](../UX_PRINCIPLES.md) lists what public text did answer). Cost per item is an **ESTIMATE**: one search plus one screen detail; the real unit and price are unverified.

| # | Service | Product (web) | Exact screen and state | Target element | Design question | Est. cost | Running balance | Fallback |
|---|---|---|---|---|---|---|---|---|
| 1 | nicelydone | Notion | Empty line after typing `/`, menu open | Slash menu | Row anatomy (icon, name, hint), grouping, height, filtered and empty state → our `/homework`, `/table` menu | 2 calls (cumulative 2) | unknown | Pixlpin slot 1 |
| 2 | nicelydone | Notion | Pointer over a nested block; handle menu open | `+` and ⋮⋮ handle | Gutter position and size, how nesting shows, what the handle menu offers | 2 calls (cumulative 4) | unknown | Pixlpin slot 2 |
| 3 | nicelydone | Notion | Simple table, cursor in a cell, hover on an edge | Row and column handles, add bars, header toggle | Which table controls show at once; where header options live | 2 calls (cumulative 6) | unknown | Pixlpin (ranked third) |
| 4 | nicelydone | Craft | Sign-in, initial state and SSO state | **Craft SSO login card** | Card size, button order and hierarchy → our sign-in card | 2 calls (cumulative 8) | unknown | Public Craft sign-in page viewed in a browser (free) |
| 5 | nicelydone | Craft | Document library, cards and list | Cards, list, view switch, create button, search | Owner's light reference: grouping, whitespace, selected state | 2 calls (cumulative 10) | unknown | Brief description only |
| 6 | nicelydone | Notion | Dark page inside a sidebar section, with view tabs and a short dated list | Sidebar, selected item, tabs, list rows | Owner's dark reference: quiet rail, compact history, unobtrusive dates | 2 calls (cumulative 12) | unknown | Brief description only |
| 7 | nicelydone | Notion | Search opened, before typing | Search modal | Recents, preview, filters → our command palette | 2 calls (cumulative 14) | unknown | Skip |
| 8 | nicelydone | Craft | Daily note with tasks, one overdue | Tasks beside prose | How tasks sit in a document → daily notes | 2 calls (cumulative 16) | unknown | Skip |
| 9 | nicelydone | Notion | Page with backlinks, popover open | Backlink line under the title | Weight and placement → subject pages | 2 calls (cumulative 18) | unknown | Skip |
| 10 | nicelydone | Craft | Tasks, Today | Task rows, quick add | Density, date chip, link to the source document | 2 calls (cumulative 20) | unknown | Skip |

Order: 1 → 4 are the brief's must-haves, and each of them gets ONE search before any item gets a second, so the Craft sign-in card is not starved by its rank. 5 and 6 replace the two owner images that were not found on this machine; 7 → 10 only if allowance remains. "Cumulative" is the estimated call count if every item above it was captured; the real balance stays unknown until the owner supplies it.

**Pixlpin (second, two free screens, reserved):** it is UNKNOWN whether a search alone, or only opening a screen, consumes a free screen, so the first Pixlpin call is treated as spending one. Used only after nicelydone credits are exhausted, for the two highest-value **Notion** screens still missing. Fallback ranking: (1) slash menu, (2) block hover and drag handle, (3) table controls, (4) search modal. No duplicates of what nicelydone already delivered; no substitute screens from other products.

**Proposed caps (for approval):** nicelydone: the free allowance only, at most 20 calls, at most two searches per item before moving on; Pixlpin: exactly its two free screens; no upgrade or credit purchase on either. If the first nicelydone call shows a different cost unit, stop and re-plan before the second.

After each capture: log date, service, screen and state, local file name, actual charge, remaining balance and the lesson learned in `design-refs/CAPTURES.md`. Publish only our own analysis and permitted links. Refresh [../DESIGN_LANGUAGE.md](../DESIGN_LANGUAGE.md) and [../UX_PRINCIPLES.md](../UX_PRINCIPLES.md) before any M1 UI work.

## 3. Banani plan: 12 credits, hard limit

*Superseded, kept as a record.*

A generation or an edit may cost several credits, so 12 credits is **not** 12 screens. The price per action is unknown, so the first generation is also the price probe.

| Rank | Concept | Design questions it answers ([../DESIGN_PROPOSAL.md](../DESIGN_PROPOSAL.md) §11) | Cap | Brief's starting allocation |
|---|---|---|---|---|
| G1 | Shared workspace with the editor open (sidebar under the window controls, page, docked inspector, toolbar, a small table) | Does a docked inspector crowd the page at 1280; the look of the always-visible toolbar; sidebar under the title bar (compare with G3, which uses a native title bar) | 4 | 4 workspace and editor + 2 tables and formatting |
| G2 | Today and the weekly timetable in the same shell | Grid density per cell; hero card on a wide page | 3 | 2 |
| G3 | Subject overview with the Notes view, in a narrow window | Narrow-window behaviour; list density; class-type chips | 2 | — |
| G4 | Sign-in card (light; more frames only if the price probe allows) | Button order, calm centred card | 1 | 2 |
| — | Refinement of the chosen direction | — | 2 | 2 |

Rebalance against the brief's starting point: tables and formatting are folded into G1 (the captured Notion table and the ONLYOFFICE study answer more than a generated table would), the freed credits go to the timetable and the subject page, and the sign-in card drops to 1 because the Craft capture carries it.

Rules:
1. Collect the approved captures first.
2. Before each billable action read the remaining balance and the cost of that action. If the cost cannot be bounded within the approved remainder, **do not run it**.
3. Stop after G1, record the actual charge in `design-refs/BANANI.md`, and re-plan the rest from the real price.
4. If only one concept fits the budget, it is G1.
5. One agent keeps the ledger. No refills are assumed; no credits are bought.

## 4. Draft prompts (synthetic content only)

*Superseded, kept as a record.*

Shared preamble for every prompt: *Desktop app for students, "Tabula": a calm school planner and notebook. Paper-like flat surfaces, no shadows or gradients, continuous rounded corners (8 px cells, 12 px cards). Font Inter; times and countdowns in a rounded font with tabular digits. Icons: Lucide outline. Colours: action ink blue #2541B2 (dark theme #8EA2FF); red #C62828 only for overdue and cancelled; yellow #FFE04A only for a hand-drawn "NOW" marker on the current lesson; page #F2F2F7 with white cards (dark: black page, #1C1C1E cards). Subjects are solid colour squares with an emoji and a three-letter code (red SJL, orange MAT, teal CHE, cyan BIO, brown NEJ). All names and content are invented. Window 1280 × 800. No promotional banners, chat, avatars of real people or stock photos.*

- **G1:** *Left sidebar 240 px that runs the full window height, including under the window controls: workspace switcher "Lyceum Dúbrava – 2.B · 2026/27", search field "Search or jump to… Ctrl K", groups Planner (Today, Timetable, Tasks 3, Exams, Review 12), Subjects (five subjects with coloured badges, Biológia expanded with three pages), Notes (Daily notes, All pages), footer Settings. Centre: a note page "Bunka – mitóza" with breadcrumb, lesson chip "Tue 13 Oct · 3rd period · 214", a visible formatting toolbar (bold, italic, underline, headings, lists, checkbox, quote, code, formula, table, link), two paragraphs, a homework block with a checkbox "Pracovný list – bunka · due Thu", and a 3 × 4 table with a header row. Right inspector 320 px, docked: Lesson, Tasks from this page (2), Linked exam, Flashcards (14) with a Review button, Backlinks. Light theme. (If the price probe allows a second frame: the same screen with the inspector closed.)*
- **G2:** *Same shell. Centre: a weekly timetable laid out like a printed Central-European school timetable: Monday to Friday as rows and periods 1–8 as columns with start and end times in the column headers; each lesson is a solid subject-coloured cell with emoji, three-letter code, room and teacher; one lesson spans two periods; the current lesson has a yellow and black ring; one cancelled lesson is dimmed and struck through; small corner badges for a task count and an exam. Header: week arrows, "Week B", view switch Grid / Week / Day / Tiles. Second frame: the Today page with a hero card (yellow NOW marker, "until 10:45", lesson name, room, teacher, progress bar, "25 min left", next lesson) and lists "Due today" and "Rest of today". Dark theme.*
- **G3:** *Same shell in a NARROW window, 1024 × 640, native title bar, inspector closed. A university timetable: subject page "Organická chémia" with a header (badge, lecturer, room, next class), a segmented control Overview / Notes / Tasks / Exams / Lessons / Grades with Notes selected, filter chips All / Lecture / Seminar / Lab (this subject has all three class types), and a plain list of eight pages with title, class date and "edited" time in quiet grey. Light theme.*
- **G4:** *A centred sign-in card on a plain page: small Tabula wordmark placeholder, heading "Sign in to sync", email field, primary button "Continue", divider, buttons "Continue with Google" and "Continue with Apple", quiet link "Use a password instead", text link "Use Tabula without an account". Light theme. Only if the price probe allows more frames: six-digit code entry with "Resend code", and a dark version.*

Prompts contain no private source, no identifiable people and no third-party captures.

## 5. Visual approval checkpoint

*Superseded, kept as a record.* *Passed on 2026-12-30.*

Presented to the owner after the captures and the Banani concepts exist:
- the strongest original concepts and one recommended direction, with what to keep and what to change;
- evidence against the mobile identity and both desktop references;
- light, dark and narrow-window notes;
- remaining budgets on all three services.

If a tool is blocked, clearly labelled local alternatives (HTML sketches built from the proposed tokens) are shown with the gap stated. **No production shell and no M1 UI work starts before the owner's visual approval.** Independent M0 core work and disposable prototypes may proceed after P1 approval.

## 6. Owner choices

*Superseded, kept as a record.*

| Choice | Recommended | Alternative | If deferred | Decide by |
|---|---|---|---|---|
| Confirm the three balances | Read them from the account pages and pass on the numbers | Approve "probe one call, then report" on nicelydone | No capture or Banani work can start | P1 approval |
| Capture caps | Free allowance only, ≤ 20 nicelydone calls, 2 Pixlpin screens | Must-haves 1–4 only | Captures wait | P1 approval |
| Banani allocation | G1 4, G2 3, G3 2, G4 1, refinement 2 | The brief's 4 / 2 / 2 / 2 / 2 | Concepts wait; M0 core can still start | P1 approval |
| Who operates Banani | Owner pastes the prompts, then selects the result for retrieval | Owner permits browser automation of the Banani web app | Concepts wait | Before the first generation |
