# Design system

Status: **authoritative for the look of the application.** The owner approved the visual direction on 2026-12-30 ([DECISIONS.md](DECISIONS.md), approvals log). This file turns the approved concept screens into a specification that can be built and reviewed without opening them. The M0 interface is a placeholder and does not follow it. Where later code and this file differ, this file wins until it is changed.

| Document | Holds |
|---|---|
| This file | values, components, states, accessibility rules. **No other document repeats a value** |
| [DESIGN_PROPOSAL.md](DESIGN_PROPOSAL.md) | where things are: navigation, screens, key states |
| [UX_PRINCIPLES.md](UX_PRINCIPLES.md) | why |
| [DESIGN_LANGUAGE.md](DESIGN_LANGUAGE.md) | what the mobile apps do, and what carries over |
| [specs/SHORTCUTS.md](specs/SHORTCUTS.md) | every key. Keys named here are repeated only to describe a component |
| [specs/REUSE_MAP.md](specs/REUSE_MAP.md) | what is adapted from other projects, and the folder it lands in |

**Marks.** Every value carries one.

| Mark | Meaning |
|---|---|
| **V** | VERIFIED: read in the concept's own style sheets (`base.css` and the page styles) or measured on its screenshots; where the text says "built", confirmed in the running application by a [review](reviews/2026-12-30-shell-today.md) |
| **P** | PROPOSED: not drawn, or a correction to what was drawn. The reason is given. May change at implementation review |
| **A** | APPROVED: drawn for this purpose and approved by the owner on 2027-01-01; **not built yet**. Becomes V when a review confirms it in the running application |

In a table with a mark column the mark covers the row. In running text it follows the value. Sizes are CSS px at 100 % zoom; write them in px. **The web view's zoom is the one way the application scales** (Ctrl/Cmd +, −, 0): it enlarges text, spacing and controls together, and the breakpoints of §6.2 see the smaller effective width (V, built).

**What the approval covers.** Sign-in, Today, timetable, subject page, notes library, note with its menus, and tasks, in light and dark. The lesson countdown was chosen separately the same day, as the sidebar foot row (§8.20). Exams and Absences were approved on 2026-12-30 too, to be built **as drawn** (§8.23, §8.24). Pictures, files, players and embeds in a note were approved on 2027-01-01, as drawn (§8.26).

## 1. Principles

1. **Glass is the room, paper is the work:** the window, the panels and the menus are translucent; anything the student reads for long or writes on is a nearly opaque sheet or card.
2. **Colour belongs to the subjects:** the shell stays neutral with one blue for actions, so that a subject's colour and emoji are what the eye finds.
3. **The present moment is the only thing in yellow.**
4. **One page, one job:** a large title, one row of views and tools, then content; details sit in the inspector, not in a second window.
5. **Quiet until needed:** handles, carets and secondary actions appear on hover *and* on keyboard focus, and nothing moves to attract attention.

## 2. Colour tokens

Names are the concept's own custom properties without the leading dashes (`pencil` is `--pencil`), so that concept, code and specification say the same word. They describe a role, not a hue: `red` is a light coral in dark.

### 2.1 Roles

| Token | Light | Dark | Use | Mark |
|---|---|---|---|---|
| `text` | `#1B1D26` | `#F1F0F0` | primary text | V |
| `pencil` | `#505462` | `#B0B0B8` | secondary text and quiet icons; may carry data | V |
| `ink` | `#2541B2` | `#A3B3FF` | links, focus ring, selected outline, today's label | V |
| `ink-soft` | `rgba(50,84,223,.11)` | `rgba(142,162,255,.16)` | today's row, pressed icon button, selected block or table row | V |
| `btn` | `#3254DF` | `#4A66E8` | fill of the primary button, checked box, progress, today in a calendar | V |
| `on-btn` | `#FFFFFF` | `#FFFFFF` | text on `btn` | V |
| `red` | `#9E1616` | `#FF8A83` | overdue, cancelled, destructive, over a limit, the now-line | V |
| `changed` | `#8F4A00` | `#FFB340` | a changed lesson, near a limit | V |
| `hl` | `#FFE04A` | `#FFE04A` | the present moment only (§5); text on it is black | V |
| `line` | `rgba(38,44,80,.10)` | `rgba(255,255,255,.085)` | hairlines, card outline | V |
| `line2` | `rgba(38,44,80,.19)` | `rgba(255,255,255,.17)` | outline of buttons, chips, tables | V |
| `edge` | `#7C8090` as drawn; **build `#686C7C`** | `#8E8E96` | outline of an empty checkbox, neutral dots. The drawn light value is 2.98:1 on the page and 2.58:1 on a selected row; the new one is 3.96 and 3.42 | light P, dark V |
| `hover` | `rgba(38,44,80,.055)` | `rgba(255,255,255,.055)` | overlay | V |
| `sel` | `rgba(38,44,80,.085)` | `rgba(255,255,255,.095)` | overlay; also the track of bars and segmented controls | V |
| `pressed` | `rgba(38,44,80,.12)` | `rgba(255,255,255,.14)` | overlay while the button is held; not drawn | P |
| `toward` | `#10121A` | `#FFFFFF` | the end a subject colour is mixed towards to become readable text (§4) | V |
| `text-selection` | `rgba(50,84,223,.22)` | `rgba(142,162,255,.30)` | selected characters; not drawn | P |
| `media-bar` (**new**) | `rgba(16,18,26,.74)` | `rgba(16,18,26,.74)` | the play button and the controls that lie on a video (§8.26); text and icons on it are white. Not a glass surface: no blur | A |

### 2.2 Backdrop

The backdrop lies inside the window, behind everything. The desktop behind the window never shows through.

| Part | Light | Dark | Mark |
|---|---|---|---|
| Gradient, 155° | `#9DB8F6` 0 %, `#C6CEF8` 36 %, `#EBD6EA` 68 %, `#FBDDA0` 100 % | `#24367F` 0 %, `#1B2250` 38 %, `#1E1730` 70 %, `#4A3A14` 100 % | V |
| Two large sheets of school paper | squared (22 px grid), rotated −14°, lower left; ruled (28 px lines), rotated 11°, upper right; radius 26 | same | V |
| Sheet fill | `rgba(255,255,255,.50)` | `rgba(142,162,255,.055)` | V |
| Sheet lines | `rgba(37,65,178,.20)` | `rgba(142,162,255,.10)` | V |
| Behaviour | fixed to the window; does not scroll, move or change with the subject; `aria-hidden` | same | V |

### 2.3 Glass and paper surfaces

`blur` is `blur(28px) saturate(1.5)` (V) in both themes, with the `-webkit-` form for WKWebView (V).

| Token | Where | Light | Dark | Blur | Radius | Mark |
|---|---|---|---|---|---|---|
| `pane` | the whole window over the backdrop; title bar, sidebar and page lie directly on it | `rgba(255,255,255,.58)` | `rgba(23,23,25,.84)` | yes | 0 | V |
| `side` | inspector, on top of `pane` | `rgba(255,255,255,.46)` | `rgba(255,255,255,.055)` | yes | 20 | V |
| `float` | menus, popovers, toolbar, inspector and sidebar as overlays | `rgba(255,255,255,.90)` | `rgba(44,44,49,.92)` | yes | 20; toolbar 14 | V |
| `paper` | page sheet, timetable sheet | `rgba(255,255,255,.95)` | `rgba(31,31,34,.94)` | no | 26 note, 20 timetable, 24 catch-up page | V |
| `card` | cards, buttons, selected segment | `#FFFFFF` | `#26262A` | no | §3.1 | V |
| `nested` | table header, callout, chips on paper, disabled button | `#F1F2F6` | `#2D2D32` | no | §3.1 | V |
| `pill` | search field, "+" tile, floating icon groups, insert rows | `rgba(255,255,255,.92)` | `rgba(255,255,255,.13)` | no | §3.1 | V |
| `cream` | "Cream" paper of a page | `#FCF6E4` | `#302C20` | no | as its sheet | V |
| `glint` | 1 px border of every glass surface | `rgba(255,255,255,.85)` | `rgba(255,255,255,.10)` | – | – | V |

The sidebar has no surface of its own when docked: it is `pane`, without a divider (V).

**Rules (P).** At most three blurred layers above one another (window, panel, one menu); a submenu keeps the `float` fill without a second blur if the performance test needs it. Never blur a surface that scrolls under the pointer, such as cards or rows. Text never sits on the bare backdrop.

### 2.4 The solid variant

Used when the student chooses it, when the system asks for reduced transparency, or when `backdrop-filter` is missing (V). The layout does not change by a pixel.

| Token | Light | Dark | Mark |
|---|---|---|---|
| backdrop | `#DDE2F0`, no paper sheets | `#101013`, no paper sheets | V |
| `pane` | `#F6F7FB` | `#19191B` | V |
| `side` | `#FFFFFF` | `#202023` | V |
| `paper` | `#FFFFFF` | `#212124` | V |
| `float` | `#FFFFFF` | `#2A2A2E` | V |
| `glint`, blur | transparent, none | transparent, none | V |
| all other tokens | unchanged | unchanged | V |
| `pill` | unchanged; over a solid `pane` it reads as white | unchanged | V |

Setting: Settings, Appearance, "Transparency": **System** (default), Glass, Solid (P). `prefers-reduced-transparency` is read by the concept (V); whether each web view reports the system switch is untested, which is why the setting exists on every platform.

### 2.5 More contrast, and Windows contrast themes

| Case | Rule | Mark |
|---|---|---|
| `prefers-contrast: more` | solid variant; `line` at 35 % and `line2` at 60 % of its colour; `pencil` `#33363F` / `#D6D6DC`; `edge` becomes `pencil`; `ink` `#1A2F85` / `#B4C2FF` (the mobile values) | P |
| `forced-colors: active` | system colours for text, surfaces, borders and focus; no backdrop, blur or shadow; subject emblems and tiles keep their fill with `forced-color-adjust: none` and get a 1 px `CanvasText` outline | P |

## 3. Shape, space, type, elevation

### 3.1 Radii

| Radius | Used for | Mark |
|---|---|---|
| 5 | square checkbox, year mark, page thumbnail | V |
| 6 | key cap | V |
| 7 – 9 | workspace mark 7, icon button 9, blocks 9, chips on paper 9, time-based tile 9 | V |
| 10 – 12 | sidebar row 10, menu row 11, period tile 11, table 12, list row 12, search field 12, insert row 12, inner page of a cover 12 | V |
| 13 – 14 | slash row 13, icon group 13, board card 13, "+" tile 14, toolbar 14, callout 14, date tile 14 | V |
| half the height | buttons, view tabs, segmented control, filter chips | V |
| 16 – 18 | library list row 16, cards and covers 18, board column 18 | V |
| 20 – 22 | panels, menus, timetable sheet 20; hero card 22 | V |
| 26 | the page sheet | V |
| 36 | the sign-in card | V |
| size × 0.28 | subject emblem | V |

Nested corners follow the outer one: inner radius = outer radius − gap. A cover is 18 outside, 7 gap, 12 inside (V). Media in a note (A): picture and video 12; file card, sound player, link card, website and the controls on a video 14; the small file sheet 5, with a folded corner.

### 3.2 Spacing

The concept has no named scale. The most used distances, in order, are 8, 12, 9, 7, 10, 14 and 20 (V). **Build with 2, 4, 6, 8, 10, 12, 14, 16, 20, 24, 28** (P) and take an off-scale value only where a component table below names it.

| Distance | Value | Mark |
|---|---|---|
| Page side padding | 28; 22 below 1180; 18 below 860 | V |
| Page top / bottom padding | 8 / 56; 4 / 48 below 1180 | V |
| Timetable padding | 8 top, 22 sides, 16 bottom; 4, 14, 12 below 1180 | V |
| Between sections | 24 above the heading, 8 below | V |
| Between cards | 14 on Today, 16 in the preview layout, 20 in the grid | V |
| Inspector padding | 16 top, 17 sides, 60 bottom | V |
| Hover rows extend past the text edge | 12 each side on a page, 9 in the inspector, so that text stays aligned with headings | V |

### 3.3 Type

**Family:** Inter, variable and upright, **bundled with the application** (owner, 2026-12-30; SIL OFL 1.1, [DESIGN_LANGUAGE §4.2](DESIGN_LANGUAGE.md#42-fonts)). Only as a fallback, for a missing file or glyph: `Segoe UI Variable Text`, `Segoe UI`, `system-ui`. Emoji: `Segoe UI Emoji`, `Apple Color Emoji`, `Noto Color Emoji` (V). Code: JetBrains Mono (P). The rounded number font of mobile is **not** used: the approved screens set times in Inter with `font-variant-numeric: tabular-nums`.

| Role | Size | Weight | Line height | Tracking | Mark |
|---|---|---|---|---|---|
| Note title | 36; 29 below 1180 | 700 | 1.2 | −0.035 em | V |
| Subject or exam title | 34 | 700 | 1.15 | −0.035 em | V |
| Page title | 32; 27 below 1180; timetable 28 | 700 | 1.15 | −0.03 em | V |
| Large number (days left, totals) | 26 – 30 | 700 | 1.1 – 1.25 | −0.03 em | V |
| Sign-in title | 26 | 600 | 32 px | −0.02 em | V |
| Heading inside a note | 23 | 650 | 1.25 | −0.02 em | V |
| Hero title | 21; 18 below 1180 | 600 | 1.25 | −0.025 em | V |
| Card title | 17 | 600 | 1.25 | −0.02 em | V |
| Inspector title | 16 | 600 | 1.25 | −0.015 em | V |
| Note body | 16 | 400 | 1.6 | 0 | V |
| Section heading | 15 | 600 | 1.25 | −0.015 em | V |
| Interface text (base) | 14 | 400 | 1.45 | 0 | V |
| Control label | 14 | 500; primary and selected 600 | 1.45 | 0 | V |
| Sidebar section label | 13 | 650 | 1.25 | 0 | V |
| Secondary data (subject, date in a row) | 13 | 400 | 1.45 | 0 | V |
| Metadata, inspector labels | 12 | 400; labels 500 | 1.35 | 0 | V |
| Smallest text that carries data | 11: key caps, weekday initials, week mark | 500 – 700 | – | 0 | V |
| Preview text inside a page card | 10 – 11 | 400 – 600 | 1.55 | 0 | V, decoration only: hidden from screen readers, never the only place of a fact |

Rules: sentence case everywhere; the word NOW is the only capitals; no text under 11 px outside previews; times, dates, counts and grades always use tabular figures; titles use `text-wrap: balance`; one-line text ends in an ellipsis and its full form is in the tooltip and the accessible name.

### 3.4 Elevation

| Token | Light | Dark | Use | Mark |
|---|---|---|---|---|
| `lift` | `0 1px 2px rgba(30,40,90,.07), 0 6px 18px rgba(30,40,90,.07)` | `0 1px 2px rgba(0,0,0,.3), 0 6px 18px rgba(0,0,0,.18)` | cards, "+" tile, timetable sheet | V |
| `panel` | `0 1px 2px rgba(30,40,90,.06), 0 12px 40px rgba(30,40,90,.11)` | `0 12px 40px rgba(0,0,0,.35)` | inspector, page sheet | V |
| `pop` | `0 2px 6px rgba(30,40,90,.10), 0 18px 48px rgba(30,40,90,.24)` | `0 2px 6px rgba(0,0,0,.4), 0 20px 52px rgba(0,0,0,.6)` | menus, popovers, overlay panels, a hovered card | V |
| outline | `0 0 0 1px` of `line`, always with a shadow | same | every raised surface | V |
| primary button | `inset 0 1px 0 rgba(255,255,255,.22), 0 2px 8px rgba(50,84,223,.30)` | same | primary and split button | V |

### 3.5 Motion

| What | Value | Mark |
|---|---|---|
| Colour and shadow of rows, buttons, covers | 120 ms, `ease` | V |
| Countdown | steps once a minute, without a transition | P |
| Spinner | one turn in 0.8 s, linear | V |
| Menu, popover, tooltip | opacity 120 ms and 4 px of travel from the anchor, `cubic-bezier(.23,1,.32,1)`; closes in 80 ms | P |
| Sidebar or inspector opening | 200 ms, `cubic-bezier(.32,.72,0,1)`; the text column does not change width during it | P |
| Toast | opacity and 8 px, 160 ms | P |
| **Changing the page** (subject, planner screen, note; asked for by the owner, 2026-12-31; built) | the new page slides in from the right, 56 px in 500 ms, and fades in on the way; the old one gives way 24 px in the same direction and is gone after 130 ms. Both on one curve, `--move` `cubic-bezier(.2,.08,.2,1)`, Apple's default spring without a bounce. Going back (Back, or the link with a back arrow above a page) is the mirror image. **Faster** (Settings): the same in 320 ms, 40 px and 12 px. The new page is whole at half the time. A page of more than 1,500 elements leaves at once instead, so that the click stays quick. Only opacity and position, so text stays sharp. Sidebar, title bar and inspector stay still, and the new page can be used from its first frame. No movement at a cold start, for tabs, from the keyboard, within 250 ms of the last navigation, with None or with reduced motion. Reasons: [the study](research/2026-12-31-page-transitions.md) | V |
| **Media landing** (**new**): a picture or file the student drops, or puts in with the pointer; a link that becomes a page | 500 ms on `--move`, **Faster** 320 ms, **None** 0. The blocks below make room in the same movement. A dropped picture grows out of a thumbnail 160 wide under the pointer into its place, from 92 % opacity, on top of the text that moves; a file card fades in and comes down 14 px. Built for pictures and files. Not built: a page unrolling downwards out of the link's own line, its website fading in within 200 ms once loaded | A |
| **Drop line**, width and height handles, number, veil over a website (**new**) | in 120 ms; the drop line leaves in 80 ms. Built: the drop line (it leaves at once) and the width handle | A |
| **Resizing** (**new**) | follows the pointer, without easing. It catches at 25, 50, 75 and 100 % and closes the last pixels in 80 ms. A size chosen in the menu takes 200 ms, `cubic-bezier(.32,.72,0,1)`. Built for the width; **None**: both at once | A |
| **Copying a file** (**new**) | the bar moves for 200 ms, linear, from one report to the next; the change to the finished card takes 200 ms. Not built: the card changes at once | A |
| **Start-up** (decided by the owner, 2026-12-30; in progress on `feature/launch`) | while the app loads, the Tabula mark plays the mobile launch animation once: the highlighter swipes in, the three tiles light up in turn. Then the parts of the window enter once, quietly. It has a purpose: behind it Today, the week, the subject list and the font are made ready, and the other views are loaded ahead, so that nothing pops in afterwards. The app waits for the swipe (0.3 s, accepted by the owner) and for what the first view needs, and can be used from then on, while the mark fades and the parts enter. When it takes long, the tiles go on, quiet words come under the name after 1.5 s and change every 3 s, and after 10.5 s it offers Try again, Open anyway (for the network: Continue offline) and Close. Only data that cannot be opened keeps the app closed: then the screen says why and what to do at once, with Try again and Quit Tabula. It is to become the recovery screen of RECOVERY_AND_MIGRATION §4. Only a new process plays it: a window that comes back from the tray is as it was left. The mark is also the icon of the app, the window, the taskbar and the tray | P |

**Never moves by itself:** the backdrop, blur values, the now-line, the NOW marker, text while typing, numbers, cards on hover (only their shadow changes), lists when data arrives. Blocks of a note move only to make room for what the student just put in or resizes with the pointer. A picture or page that loads, a change that arrives by sync, undo, redo and everything done from the keyboard, paste with its keys included, are there at once (A). The now-line, the marker and numbers come in with their page when the page changes, and stay still after that. Nothing blinks, loops or shimmers except a spinner while work is running and the drawn loop of a character in an empty or waiting state (§7.1).

**Animations, a setting** (owner, 2026-12-31; built): Settings, under Transparency, a segmented control with **Default**, **Faster** and **None**. Default and Faster differ only in the change of a page and in media landing in a note (the second A, built for pictures and files); everything else is short already. The choice counts at once, on this computer only, and is not synced. When the system asks for reduced motion, that always wins and counts as None; the row then says so.

**None and reduced motion are one state:** every transition is instant, media stands in its place at once, handles, numbers, the drop line and the veil still appear because they inform, the spinner becomes a static ring with its text, scrolling jumps, the start-up mark stands still, a pressed button does not shrink. It is `data-motion="none"` on the root element, set by `static/launch.js` before the first paint and by `shell/motion.svelte.ts` afterwards. One rule in `static/launch.css` stops every animation and transition; scripts ask `motionNow()`. So a component simply writes its motion, and nothing else may ask for `prefers-reduced-motion` (a test checks it).

## 4. Subject identity

A subject is a **colour**, an **emoji** (or symbol), a **short code** and a **name**, from the mobile data. `s` below is its colour. All mixing is `color-mix(in srgb, …)`.

| Form | How the colour is used | Mark |
|---|---|---|
| **Emblem** | square of `s`, radius 0.28 × size, emoji at 0.58 × size. Sizes: 16 metadata, 18 sidebar and chips, 20 default, 32 – 34 rows, 40 inspector head, 46 page head | V |
| **Cover** (page preview card) | frame of `s`, 7 px at the top and sides, none at the bottom, inner page radius 12 12 0 0; inner white ring `rgba(255,255,255,.22)` | V |
| Cover paper: plain / cream | `card` / `cream` | V |
| Cover paper: subject tint | 17 % `s` in `card`; title 38 % `s` in `#10121A` (light) or `#FFFFFF` (dark) | V |
| Cover paper: dark | 26 % `s` in `#0C0C10`; text `#F4F3F1`, secondary `#D2D0CE`, title white, in both themes | V |
| **Chip** | neutral chip with an 18 px emblem; the chip itself is never coloured | V |
| **Tile, soft** | fill 22 % `s` in `card` (dark 27 %); text 34 % `s` in `#10121A` (dark 38 % in `#FFFFFF`); 4 px left edge of `s` | V |
| **Tile, full** | fill `s`; text black or white, whichever contrasts more; no edge | V |
| Tile, past: soft | fill 9 % `s` in `card`; text `pencil`; edge 45 % `s`; emoji at 60 % | V |
| Tile, past: full | 50 % `s` with `#F7F7FA` (light) or `#151517` (dark), then black or white text | V |
| **Due bar** in the week | as a soft tile, 22 high, radius 7 | V |
| Calendar mark | 14 × 4 bar of `s` under the day number | V |

### 4.1 Contrast of subject colours

Computed for all 48 palette colours of [DESIGN_LANGUAGE §3.1](DESIGN_LANGUAGE.md#3-subject-identity) and for black, white and the pure screen colours as custom choices. The number is the worst case (V, computed from the values above).

| Pair | Light | Dark | Rule |
|---|---|---|---|
| Text on a soft tile | 6.04 | 6.21 | safe for any colour |
| Text on a past soft tile | 6.16 | 5.30 | safe |
| Text on a full tile | 4.58 or better by construction | same | choose black or white by contrast, never by lightness guess |
| Text on a past full tile | 5.00 | 4.58 | safe |
| Title on tinted paper | 5.24 | 6.10 | safe |
| Secondary text on tinted paper | 5.07 | **4.04** | in dark use `text`, not `pencil`, on tinted paper, **both on the page sheet and inside its page cards** (P; the concept uses `pencil`) |
| Text on dark paper | 7.82, secondary 5.64 | same | safe |
| Edge, frame or emblem against its surroundings | down to 1.0 | down to 1.0 | **a subject colour is never the only sign of anything**: the name or code is always beside it. If `s` is under 1.5:1 against its surface, add a 1 px `edge` outline (P) |

The colour is data. Set it as a custom property from script (`style.setProperty` or Svelte's `style:` directive); the application's content security policy blocks literal `style` attributes in markup (P).

## 5. The present moment

| Element | Specification | Mark |
|---|---|---|
| **NOW marker** | the word NOW in black, 12 px, weight 800, tracking 0.04 em, on the hand-drawn highlighter shape in `hl`; padding 5 10 5 11. The shape is the mobile one, stretched to its content | V |
| Where it appears | Today's current lesson; the lesson row in the inspector's Info tab; as the shape alone behind the **number of the current period** in the grid header and behind the **minutes** in the last five minutes of the countdown | V |
| **Current-lesson tile** | full fill with black or white text while its neighbours are soft; ring: 2 px black outside, 3 px `hl` inside; no left edge | V |
| Ring on a yellow or dark case | when the fill is under 1.5:1 against `hl`, add a 1 px black line inside the yellow; in dark, the outer black line may be invisible, the yellow one carries it | P |
| Now-line in the week | 1.5 px `red` line across the week, behind the tiles; label with the time (12 px bold on `red`, radius 7) in the hour column; 10 px dot with a 2 px `card` ring on today's column | V |
| Today's row in the grid | day label on `ink-soft` in `ink`, radius 12 | V |
| Today in a calendar | `btn` fill, white, radius 8 – 9 | V |
| Progress of the lesson | 6 px bar in `btn`, always with "25 min left" and the times | V |

**Yellow means now and nothing else.** Two uses are not statements and stay: the application icon, and the stroke drawn on the exercise book behind the sign-in card. A yellow *subject* is an emblem or a tile, never a highlighter shape. The state is also said in words for screen readers ("now").

## 6. Layout

### 6.1 Frame

| Part | Size | Mark |
|---|---|---|
| Title bar | 50 high, full width, over sidebar and page; three columns: navigation, centre 200 – 440, tools and window controls | V |
| Sidebar | 252 docked, full height under the title bar | V |
| Page | the rest; content at most 1240 wide including padding, centred; library and timetable 1300 | V |
| Inspector | 306 column = 294 panel + 12 margin at the right and bottom | V |
| Page sheet (note) | fills the page area with margins 4 left, 14 right, 12 bottom (2, 10, 10 below 1180); scrolls inside itself | V |
| Text column of a note | 704 including 32 padding, so **640 of text**; below 1180, 54 padding | V |
| Full width (Style tab) | the column grows to the sheet minus 32 each side | P |

### 6.2 The size table

This is the only place where breakpoints are defined.

| Window width | Sidebar | Inspector | Title bar | Page | Mark |
|---|---|---|---|---|---|
| **≥ 1180** | docked, 252 | docked; can be closed | search 200 – 440 | padding 28 | V |
| **860 – 1179** | docked, 226 | overlay from the right edge, `float`, 306, under the title bar, closed at start | search 180 – 330; "Saved" becomes its icon | padding 22 (timetable 14), smaller titles; the teacher leaves the grid tiles; Today shows 3 recent pages, the library 3 preview columns; the "Created" column goes | V |
| **600 – 859** | overlay, 252, `float`, 10 px from the edges, closed at start | overlay | search takes the free width | padding 18; from 760 down Today stacks (now, due, rest) | V; grid scrolling below is P |
| **below 600** | overlay | overlay over the full width | search shrinks to its icon | one column; the timetable becomes its list | P |
| **Effective width under about 440** (reached by zoom) | overlay | overlay | back and forward hide, their keys stay; under about 380 the collapsed countdown hides; under about 280 the search field hides; under about 200 only the sidebar button and Close remain | as below 600 | P |
| **Window at first start** | docked | docked | – | **1280 × 800** | V, built |
| **Minimum window** | – | – | – | **480 × 360** at 100 % zoom | V, built |

| Window height | Change | Mark |
|---|---|---|
| ≤ 760 | the sign-in card tightens: 58 top padding, no minimum height | V |
| ≤ 700 | the slash menu drops its key hints and shows fewer rows before scrolling | V |

**One rule for the timetable grid** (P, unchanged from the earlier plan). The grid is a data table, which WCAG 1.4.10 exempts from reflow: under 64 px per period it scrolls sideways with the day labels fixed and the current period in view. The list replaces it in exactly three cases: a window under 600 px; fewer than three period columns fit; the student chooses it. Everything else reflows without sideways scrolling at every width and at 200 % zoom.

Opening an overlay moves the focus into it, Esc closes it and returns the focus, and a click outside closes it. Overlays do not dim the page (V: drawn without a scrim).

**Resizing (P).** The sidebar can be dragged between 220 and 360, the inspector between 280 and 420; the edge is a `separator` with arrow keys, and a double-click restores the default. Closed panels are `visibility: hidden`. The text column never changes width while a panel opens or closes if it still fits.

## 7. States common to all components

A component section names only what differs.

| State | Look | Mark |
|---|---|---|
| Default | as specified | V |
| Hover | `hover` overlay on rows and quiet buttons (library rows are drawn with `sel`, which makes hover look like selected: **use `hover` there too**, P); `nested` on outlined buttons and chips; cards keep their place and take `pop`; tiles get an inner 1.5 px ring in their text colour at 40 % | V |
| Focus-visible | 2 px `ink` outline, 2 px away; follows the radius. Inside a clipped area the outline sits inside the edge (−2 px, P). A focused block has `ink-soft` fill and a 1.5 px `ink` outline. A picture, video, card or embed in a note, focused or selected, has no fill, because a tint behind a picture cannot be seen: 2 px `ink`, 3 px away (A) | V |
| Pressed | `pressed` overlay; primary: 88 % `btn` with black | overlay P, primary V (drawn as hover) |
| Selected | `sel` overlay, weight 600 for a name; secondary text switches to `text`. In a grid or on a board: 2 px `ink` outline | V |
| Selected and hovered | stays `sel` | P |
| Disabled | text `pencil` on `nested`, no border or shadow; icon buttons at 45 %. Two kinds: **inactive** (native `disabled`, not operable, no focus) where the missing input is directly above it, as on the sign-in card; **unavailable** (`aria-disabled`, stays focusable, tooltip with the reason) everywhere else. Only the first may fall under 4.5:1 | look V, behaviour P |
| Loading, short | nothing for 300 ms, then the last content stays with a spinner in the control that started the work, whose label says what is happening ("Sending the code") | spinner and label V, delay P |
| Loading, first time | blocks of `nested` in the shape of the content, no shimmer | P |
| Empty | in the content column: one icon at 24 px in `pencil` (or a character, §7.1), one sentence, one button. No illustration is required | P |
| Error | a card where the content would be: warning icon in `red`, what happened, what to do, one button. The label stays in `text`. Never a toast alone | P; the sign-in error is V |
| Offline | local work shows nothing. A control that needs the network stays visible, disabled, with the reason. The sidebar footer says "Offline, saved locally" | P |

Colour is never the only sign: selected has weight or outline, error and overdue have an icon and words, changed has its icon, done has a tick and a line through the text.

### 7.1 The two characters (approved by the owner on 2027-01-01; built)

A **fox** folded from squared notebook paper is the main character and the face for marketing. It belongs to notes and greets at the first start. A blue **tile** come alive (a tile of the logo) is the planner's helper. Pictures: `static/characters/`, made by `tools/characters/cut.mjs`; component `ui/Character.svelte`; which state shows which pose: `ui/characters.ts`.

The fox wherever a drawing of it fits (owner, 2027-01-02); the tile keeps the states that only it has a drawing for. To switch a state back, change its line in `characters.ts`.

| State | Character, pose |
|---|---|
| First start (Today without a timetable) | fox, hello |
| Tasks: nothing to do · a search or filter with no match | tile, joy · fox, search |
| Today with no lessons (day off, holiday) | fox, yawn |
| Exams: none ahead | tile, reading |
| Absences: none | fox, hello |
| Launch screen: takes long · failed or network silent | tile, waiting · tile, offline |
| Notes: All notes empty · trash empty · a search that finds nothing | fox: hello · bin · search |
| Empty note (one empty line) · subject without pages | fox: writing · hello |
| A page, subject or address that is not there | fox, search |
| **Greeting on Today**, by day · from 20:00 | fox: hello · yawn, both still |
| Page found or restored (not wired) | fox, found |

- **Only** in empty and waiting states, and the greeting on Today. Never over work, and not in a narrow sidebar, a menu, a dialog or a toast. One character on a screen.
- **The greeting** stands at the end of Today's header row every day: 64 px, the first drawing alone, never a loop or any movement. It reaches into the row's margins, so the lessons do not move down. It is decoration: not focusable, not clickable. It is not shown when Today shows an empty state with a character, and not when the header's column is narrower than 800 px (side panels open on a smaller window): beside a long date the facts would break into more lines.
- **The empty note's fox** lies under the first line, outside the document: not selected, copied, exported or printed, and clicks go through it. It goes with the first character or block and comes back when the note is emptied.
- It takes the place of the 24 px icon of §7 "Empty", above the sentence. 120 px on the longer side (the greeting 64), never more than 160.
- It carries no information: its text alternative is empty, and the sentence says what is so.
- Movement: **drawn frames**, as in classic 2D animation (approved by the owner on 2027-01-01): further drawings in which one small part changes, stacked and shown in turn with hard changes (opacity only; rhythm in `static/launch.css`). Only that part's box comes from the edited sheet; the rest is the first drawing.
  - **Fox hello:** tail middle, up, middle, down, 0.4 s each, then 1.6 s rest in the middle.
  - **Tile waiting:** the juggling, three drawings of 0.4 s.
  - **Fox in the bin:** up 2.2 s, ducked 0.5 s.
  - **Offline, reading, pointing, joy:** two drawings of 1.5 s. The joyful tile also hops 10 px with each fall of the confetti.
  - **Still pictures** that move as a whole: asleep sways ±3° (4 s), search rises 5 px (3.2 s), the others breathe (3 px, 5 s). Tile hello, search and asleep and fox search, writing, found and yawn wait for redrawn pictures; fox asleep and joy are not shipped.
  - Default and Faster move; None and reduced motion show the first drawing, still (§3.5). The pictures are decoded at launch, so they come with their text. This is the one exception to "nothing loops" there.
- Both themes: the drawing has its own black outline, so on light paper it needs nothing; on dark a 1 px light shadow (`--art-edge`) keeps the black lines (cable, "z") visible.

## 8. Components

Folder names follow [REUSE_MAP §4](specs/REUSE_MAP.md#4-top-fifteen-for-m1-ranked-by-value-and-four-additions); a component without one is our own.

### 8.1 Title bar and window controls (`shell/`)

| Part | Specification | Mark |
|---|---|---|
| Left | show or hide sidebar, back, forward: icon buttons, 2 apart, 12 from the edge | V |
| Centre | the search field; on a note, the **breadcrumb** instead (emblem and subject, "/", page name; items radius 14, padding 4 9). Search stays reachable with its key and from the sidebar's overlay | V; "search stays reachable" P |
| Right | on a note: "✓ Saved" (13 px, `pencil`) and the star; always: reminders, inspector toggle, window controls. A page without an inspector has no toggle | V |
| Icon button | 30 × 30, radius 9, icon 16 at stroke 1.75, `pencil`; hover `hover` and `text`; pressed state on: `ink` on `ink-soft` | V |
| Windows controls | minimise, maximise, close: 42 × 34 each, icon 14 at stroke 1.4, flush with the top right corner | V |
| Windows controls, hover | `hover`; close: `#C42B1C` with white | P |
| macOS | the system's own three buttons at the left, vertically centred in the 50 px; navigation starts 78 from the edge; no drawn controls | P |
| Dragging | every empty part of the bar moves the window; double-click maximises | V, built |
| Own title bar on Windows 11 | **kept.** The review found everything working except one thing. **Known limitation:** resting on the maximise button does not open the snap menu; Windows + Z does. This is not a reason to return to native decorations | V, built |
| Breadcrumb, deep path | subject … last two parts; "…" opens a menu of the rest | P |
| "Saved" | shown only after the local database confirmed the write; "Saving" after 1 s without confirmation; "Not saved" in `red` with a button that shows why | first V, rest P |

Keyboard: the bar is a `toolbar` landmark in the tab order after the page; back and forward are disabled, not hidden, at the ends of the history.

### 8.2 Search field and command palette (`shell/palette/`)

| Part | Specification | Mark |
|---|---|---|
| Field | a button that looks like a field: 34 high, radius 12, `pill`, 1 px `line`, icon 16, "Search or jump to", key cap at the right; hover: `line2` | V |
| Key cap | 11 px, weight 500, `sel` fill, radius 6, padding 2 6, at least 20 wide; shows Ctrl or ⌘ by platform | V; ⌘ P |
| Palette | `float` panel under the field, same centre, 560 wide (window minus 24 when narrower), at most 440 high; input row 44; rows 40 with an 18 px emblem or icon, title, place in `pencil`, shortcut at the right; group labels as in menus | P, not drawn |
| Palette states | opens with recent items; first result selected; late results never move a selection the student made; loading per source; "Nothing found for …" with "Search everywhere"; offline makes no difference, because the index is local | P |

Keyboard: ↑ ↓ move, Enter opens, Esc closes and restores the focus; `combobox` with `aria-activedescendant`.

### 8.3 Sidebar (`shell/tree/`)

| Part | Specification | Mark |
|---|---|---|
| Order | workspace switcher, New page, main views, Subjects, Starred, Years, the lesson countdown while it runs (§8.20), footer ([DESIGN_PROPOSAL §2](DESIGN_PROPOSAL.md#2-navigation-map)) | V |
| Row | 28 high, radius 10, padding 0 9, gap 10, icon 17 in `pencil` or an 18 px emblem, name, optional count (12 px, tabular) | V |
| Row states | hover; current: `sel`, weight 600, icon in `text`, `aria-current="page"`; not coloured | V |
| Page row under a subject | no icon, text starts at 37, `pencil`; hover or current: `text` | V |
| Caret | 16 px at the right of a subject, on hover, on focus and while open; turned 90° when open. Clickable area 24 × 28 (P) | V |
| Section label | 13 px, weight 650, padding 13 9 5; not a button | V |
| Year mark | 18 × 18, radius 5, `sel`, the class number | V |
| Scrolling | the list scrolls between switcher and footer without a visible bar and fades out over its last 28 px (while the countdown row is shown it ends at that row's hairline instead, without the fade); a thin bar appears while scrolling with a mouse (P) | V |
| Footer | hairline, settings, recently deleted, and the storage line ("Saved locally"; signed in: "Synced 10:42", "Offline, saved locally", "Not synced" with an icon) at 12 px. A failed sync or save is never shown only here: the title bar shows it too | first V, rest P |
| Comfortable density | rows 32 high, chosen in Settings | P |
| Empty subject list | one quiet row: "Add your subjects" | P |

Keyboard: one `tree` with levels; ↑ ↓ move, → opens, ← closes or goes to the parent, Home and End, Enter opens the page, F2 renames, the context menu holds everything the mouse can do, including "Move to…" instead of dragging.

### 8.4 Workspace switcher

24 px mark (radius 7, `btn`, class code in white, bold; drawn at 10 px, **build at 11**, P), name at weight 600, chevron 14; row radius 10, padding 5 9 (V). Opens a menu (P): the timetables of this year with a tick, "Earlier years", "New timetable", and, when signed in, the account line. Keyboard as a menu button.

### 8.5 Buttons

| Kind | Specification | Mark |
|---|---|---|
| Outlined (default) | 32 high, radius 16, padding 0 14, gap 7, weight 500, `card`, 1 px `line2`; hover `nested` | V |
| **Primary** | same size, `btn`, white, weight 600, elevation of §3.4; hover 88 % with black. One per region: page header, inspector or dialog | V |
| Quiet | no fill or border, `pencil`, padding 0 10; hover `hover` and `text` | V |
| Split "New" | 32 high; "New" and a chevron part with a 1 px `rgba(255,255,255,.28)` divider; the chevron opens kinds and templates | V |
| "+" tile | 44 × 44, radius 14, `pill`, `lift`; inside, a 22 px disc in `text` with a "+" in `card`. Creates the main thing of the page: a page on Today and All notes, a task, an exam, an absence, a lesson | look V, meaning per page P |
| Icon group | 40 high, radius 13, padding 4, `pill`, `lift`; buttons 34 × 32, radius 9, icon 18; on: `sel` | V |
| Text link | `ink`, weight 500; underline on hover; in running text always underlined (P) | V |
| Destructive | outlined with `red` text and an icon; as the confirming button of a dialog, `red` fill with `card` text | P |
| Loading | the label changes to what is happening, spinner 15 px in front, width does not shrink, `aria-busy` | V in sign-in |

Keyboard: Enter and Space. A split button is two buttons in the tab order.

### 8.6 Chips and tags

| Kind | Specification | Mark |
|---|---|---|
| Chip | 28 high, radius 14, 13 px, `card`, 1 px `line2`, emblem or icon, optional chevron; hover `nested` | V |
| Chip on a page (note header) | 30 high, radius 9, `nested`, no border | V |
| Link to a page, in a line of text | radius 8, `nested`, 0.9 em, subject tile 14 (else the page icon) and the title; hover `sel`; selected: 2 px `btn` outline; gone: `pencil`, struck through "Deleted page" / "Page not found", not a link | built |
| Add chip | dashed 1 px `line2`, `pencil`, "+" | V |
| Editable chip (quick add, homework) | a chip that opens a menu or a date picker; Tab moves between chips, Backspace on a focused chip resets it to the guess | first V, keys P |
| Tag | not interactive: 20 high, radius 10, 12 px, `pencil` on `sel` | V |
| Status pill | 24 high, radius 12, 13 px, weight 600, dot 8 px; overdue: icon, `red` on 12 % `red`; today: `ink` on `ink-soft` | V |

### 8.7 Cards

| Card | Specification | Mark |
|---|---|---|
| Base | `card`, radius 18, outline `line`, `lift` | V |
| **Page card, grid** | 286 high, padding 17 17 0, columns of at least 206 (236 in the library), gap 20; title 17 px, then emblem 16 and date, hairline, live preview, 44 px fade at the bottom | V |
| **Page card, preview** (cover) | the cover of §4 with the page's own paper; heights follow the content; columns 16 apart: 4 in the library, 3 below 1180 | V |
| Preview order | the reading and tab order is the sort order, not column by column | P |
| Page thumbnail | 34 × 44, radius 5, a real preview at 20 % | V |
| **Current lesson** (hero) | 262 high (236 below 1180), radius 22; left 1.5 parts: NOW and "until 10:45", emblem 46 with title, room, teacher, period, then minutes left, bar, two buttons; right 1 part: the linked page in its cover | V |
| Lesson row | padding 7 12, radius 14; start and end time (44 wide), emblem 32, name and one line of state, room at the right | V |
| **Exam card, small** | emblem 32, name, date and period, days left at the right; padding 12 14 | V |
| Exam card, next | 230 high (212 below 1180), radius 22, built like the hero; days left at 28 px; topic segments; "3 of 5 topics ready" | V |
| Exam row | date tile 54 × 54 (radius 14, day 18 px, weekday 12 px), emblem 34, title and place, segments 168 wide, days left 62 wide; details in §8.23 | V |
| Notice | card with an icon, a bold sentence, a second line and one button; in the inspector radius 14, padding 10 12, icon in `changed` | V |

States: the whole card is one link named by title, subject and date; its preview is hidden from screen readers. Selected (multi-select): 2 px `ink` outline and a tick (P). Loading: `nested` block of the same size (P). A page whose preview cannot be drawn shows its first line (P). Hero without a linked page: the right part holds "No page yet" and **New page** on a frame in the subject's colour (P). The hero keeps the five mobile states ([DESIGN_PROPOSAL §4](DESIGN_PROPOSAL.md#4-key-states)); outside a lesson there is no NOW marker (P).

### 8.8 List rows with dates (`shell/pages/`)

| Row | Specification | Mark |
|---|---|---|
| Plain dated row (subject page) | 38 high, radius 12, page icon 18, title at weight 600, optional tag, date at the right in `pencil`, at least 96 wide, tabular; full date ("13 October 2026") | V |
| Library row | 62 high, radius 16, thumbnail, emblem 18 and title 15 px, one line of text; columns Lesson 132, Updated 100, Created 100 | V |
| Column header | 38 high, hairline under it; the sorted column in `text` with an arrow; a second click turns the order (P) | V |
| Last row | "+ New page" in `pencil` | V |

States: hover, current and focus as §7. Empty: "No pages in Biológia yet" and **New page**. Loading: five blocks. A page is never dropped because a date is missing: it shows "–" (all P). Keyboard: a `grid` or list with ↑ ↓, Enter, Delete with undo, Shift+↑ ↓ to select a range.

### 8.9 View tabs and the three-way view switch

- **View tabs:** 32 high, radius 16, padding 0 13, icon 16, label at weight 500, count at 12 px; current: `sel`, weight 600; row 2 apart, 14 above the content (V). Tools and "New" stand at the right end of the same row (V). When the row is too narrow, tabs move into "More" from the end; the current tab always stays (P). Role `tablist`; ← → move, the content follows on Enter or Space (P).
- **View switch:** an icon group with **Grid**, **Preview cards**, **List** (V). A `radiogroup` with names and tooltips (P). The choice is remembered per place (all notes; each subject) and does **not** depend on the theme. The concept opened light as cards and dark as a list only to show both.

### 8.10 Segmented control

Track `sel`, radius 17, padding 3; segments 26 high, at least 32 wide, padding 0 11, radius 13, weight 500; on: `card` (dark `#47474D`) with `0 1px 3px rgba(20,30,70,.16)` (V). For two to four short choices that change the same content: Week A / B, Periods / Times, 1st / 2nd term (V). More than four become a menu button (P). Role `radiogroup`, ← → move and choose (P).

### 8.11 Menus and popovers (`editor/slash/`, `editor/handle/`, `editor/table/`)

| Part | Specification | Mark |
|---|---|---|
| Panel | `float` glass, radius 20, padding 8, `pop` | V |
| Row | 33 high, radius 11, padding 0 11, icon 17 in `pencil`, label, shortcut 12 px or chevron or tick | V |
| Active row | `sel`; its hint text switches to `text` | V |
| Separator, label | hairline with margin 7 10; label 12 px, weight 500, `pencil` | V |
| Destructive row | last, `red` text and icon; when active the text becomes `text` and the icon stays `red` | last sentence P |
| Toggle in a menu | switch 28 × 17, knob 13, `btn` when on, `edge` when off; `menuitemcheckbox` | on V, off P |
| Unavailable row | shown, disabled, with the reason in its tooltip | P |
| **Formula box** (`FieldForm`, `VisualField`) | popover 540 wide, never past the window; title and the boxed tabs Visual and LaTeX (`Segmented` with `panel`) in one row; structure buttons 36 high (radius 8, `nested`; the one the caret is in: `ink-soft`, outline `btn`), group names as a radio row, symbols 30 × 30, both rows wrap. Visual: field on `card`, at least 84 high, radius 10, border 1.5 `edge` (`btn` with the caret in it), formula 26 px and centred, empty places dashed in `edge` (`btn` when chosen), the place being edited on `ink-soft`, keys in the hint as `kbd`; the caret does not blink under Animations None. LaTeX: monospace field with the current piece marked (`ink-soft`, outline `btn`); preview on `nested`, radius 12; no motion of its own ([EDITOR §2.6](specs/EDITOR.md#26-formulas-the-formula-box)) | V |
| **Slash menu** | 344 wide; groups School, Blocks (and Study, [DESIGN_PROPOSAL §4.12](DESIGN_PROPOSAL.md#412-study-tools)); row: icon tile 36 (radius 10, outline `line2`), name, one-line hint, command; padding 4 9 4 5, radius 13; footer with key hints. A preview card 204 wide beside it when there is room, never the only explanation | V |
| Slash menu, group **Media** (**new**) | after School: **Picture** ("Shown right in the note", `/image`), **File** ("Any kind. It lies in the note as a card", `/file`), **Website or video** ("Paste an address, see it here", `/embed`). The "+" beside a line opens the same list | A |
| Slash menu, filtering | group labels hide, best match first; no match: "No block called …"; typing goes on | P |
| Slash menu, height | at most 400 and never past the window; opens upwards when there is more room | P |
| **Block menu** | 262 wide, submenu 196 wide beside it, 8 apart; opened from the handle, the "⋯" button at the block's end, or the context-menu key. Turn into, Colour, Make homework, Make flashcard, insert above and below, Copy link, Duplicate, Move to another page, Delete | V |
| Block or table menu at a misspelt word | opens at the word instead of the block's end, beside it wherever there is room, and grows upwards when the suggestions come (a click within 300 ms of rows moving is ignored); on top the suggestions in weight 600 without an icon, then Add to dictionary and Ignore for now, a hairline, and the usual rows. While they are looked for: one unavailable row "Looking for suggestions…" | P |
| **Table menu** | 236 wide, from the row or column grip (18 × 26, radius 7, `btn`, dots in white); the row is marked with `ink-soft` and a 2 px `ink` outline. Header row, colour, insert, duplicate, clear, delete | V |
| Table menu, rest | the other commands of [EDITOR §3](specs/EDITOR.md#3-toolbar) (merge, split, widths) go in the same menu; the floating table bar of that section is replaced by the grips and this menu | P |
| Date picker (`shell/date/`) | month grid as in the inspector: 7 columns, rows 25, weekday initials 11 px, today filled, the shown week on `sel`; above it "Next lesson" and "Tomorrow" as rows | month V, shortcuts P |

Shortcut labels come from [SHORTCUTS](specs/SHORTCUTS.md), never from the drawing. The menus of pictures and files show no key until the table there has it as final. **Four labels in the concept are wrong and must not be built:** Make homework is Ctrl/Cmd+Shift+M (drawn: Ctrl Shift H, which is Highlight); Focus mode is Ctrl/Cmd+Shift+F (drawn: F11, which is full screen); Duplicate has no key (drawn: Ctrl D); Delete block has no key of its own (drawn: Del). The single letters drawn beside inspector actions (E, X, A, N, P, G, R) are not assigned either, and N already means "new task" in the task list: show no letter until the table has it.

Keyboard: ↑ ↓ with wrap, → opens a submenu, ← leaves it, Enter chooses, Esc closes one level, letters jump to a row (except in the slash menu, where they filter). Focus returns to the origin.

**Right click (built, owner 2027-01-02).** The web view's own menu is never shown, except with edit commands in a field for words (no redo: WebView2 never shows it) and with Copy alone on selected words of an embedded website; Rust takes every other row out on Windows, and on macOS that is open (KI-56). Every thing with actions opens the house menu at the pointer, and from the menu key or Shift+F10 at the element that has the focus; it turns to the other side where it would leave the window. Its rows are the commands the thing has elsewhere (its "…" menu, buttons, panel), destructive ones last; nothing is reachable by the right click alone. The innermost thing answers; an empty place of a view or of the sidebar offers what can be made there; while a dialog is open nothing behind it answers. A field for words keeps the web view's own edit menu, the only one that pastes without asking for the clipboard; the note's text keeps the editor's menu. A view adds a thing with one line, `{@attach offer(() => …)}` (`ui/offers.ts`; the lists of commands are in `views/menus.ts`).

### 8.12 The page sheet and the note

| Part | Specification | Mark |
|---|---|---|
| Sheet | `paper`, radius 26, `panel` elevation | V |
| Title | §3.3; then a row of chips between two hairlines: subject, lesson, exam, "+ Link" | V |
| Block | padding 4 8, radius 9; text aligned with the title | V |
| **Handle** | "+" and six dots left of the block, aligned with its first line; on hover, on focus within the block and while its menu is open. Drawn 22 × 26; **build 24 × 26** (target size) | position V, width P |
| Empty line | "Type / for homework, tables and more" in `pencil`, only on the focused empty block of a page and on an empty page | text V, when P |
| Checklist item | square checkbox 18; done: line through and `pencil` | V |
| Table | outline 1 px `line2`, radius 12, inner lines `line`, header `nested` at weight 600, 15 px, cell padding 8 12 | V |
| Selected cells | `ink-soft` and a 2 px `ink` outline | V |
| Callout | `nested`, radius 14, padding 12 15, icon 20 in `ink` | V |
| Homework block | `card`, 1 px `line2`, `lift`, radius 14, padding 11 15: round checkbox, title, "Homework, due tomorrow, 2nd period", **Open task** | V |
| Misspelt word | wavy line 1 px in `red`, 3 below the letters, in every paper, callout, highlight and coloured cell at least 3:1 (`contrast.test.ts`). No motion | P |
| Language of the note | inspector, tab Info, above the outline: two selects 32 high, 8 apart, as wide as the panel; the second is gone with "No spell-check" | P |
| Line under the page | why words are not marked: 13 px, `pencil`, above it a hairline, icon 15, link in `ink`, "×". It takes its height from the bottom of the sheet, so the text does not move | P |
| Papers | Plain, Cream, Subject tint, Dark (§4). In a dark paper all tokens inside the sheet switch to the dark values | choice V, on the sheet P |
| Link bar ("Link this page to today's lesson") | a notice under the chips, one line, dismissible | P |

Pictures, files, sound, video and websites: §8.26.

States: **loading** shows title and chips from the index at once and blocks for the text; **error** keeps the stored text readable and says what could not be opened; **read-only** (newer format, someone else's lock) shows a notice under the chips and disables the toolbar with the reason; an unknown block is a `nested` box "Made with a newer version"; a deleted linked task shows "Deleted task" with **Restore** (all P). Behaviour: [EDITOR.md](specs/EDITOR.md).

### 8.13 Formatting toolbar

A floating bar, centred at the top of the sheet, that stays while the text scrolls: 40 high, radius 14, `float` glass, padding 0 6, 10 from the top edge; buttons 30 × 30, 1 apart; groups divided by an 18 px line (V). **Always visible**, also with nothing selected.

| Group, as drawn (V) | Contents |
|---|---|
| Block style | "Text ▾" |
| Marks | bold, italic, underline |
| Lists | bulleted, numbered, checklist |
| Insert | table, formula, link |
| School | **Make homework**, icon and words in `ink` |

The other commands of [EDITOR §3](specs/EDITOR.md#3-toolbar) are not drawn. Placement (P): undo and redo before "Text ▾" when at least 660 px are free; everything else (strike, highlight, colour, clear, align, indent, image, find, read aloud, export) behind a "⋯" button at the right end, in the same groups. When narrower, the groups leave from the middle: Insert, then Lists; block style, marks, Make homework and "⋯" never leave. No sideways scrolling and no second row (the concept scrolls below 760; do not build that).

States: on: `ink` on `ink-soft` with `aria-pressed`; mixed: off, and "Mixed" as the style name; disabled with the reason in the tooltip. Keyboard: `toolbar` with one tab stop, ← → inside, Esc back to the text (P).

### 8.14 Inspector (`shell/inspector/`)

One panel for details of the selected thing. Glass `side` when docked, `float` as an overlay (V).

| Content | Specification | Mark |
|---|---|---|
| Head | emblem 40 and title 16 px with one line under it; for a task: its checkbox and title | V |
| Field row | icon 16, value; at least 29 high; an old value is struck through in `pencil` | V |
| Actions | one primary and one outlined button, 8 apart | V |
| Group label | 12 px, weight 500, `pencil`, 18 above, 5 below | V |
| Linked row | 36 or more high, radius 12, icon or checkbox, title and 12 px line, at the right a link, tag or number | V |
| Command row | 32 high, icon, label, optional key cap | V |
| **Tabs, on a note** | Insert, Format, Style, Info: 15 px, gap 16, current in `text` at weight 650, others `pencil`, hairline below | V |
| Insert | hint line, then rows 37 high (radius 12, `pill`, outline `line`, icon, name, dots). School first with icons in `ink`: Homework, Exam; then Text; Media and data | V |
| Insert, group **Media and data** | Picture, File, Website or video, Table, Formula, Code, Divider. "Picture" replaces the earlier "Image"; the website row is new | A |
| Insert, group **Study** | after School: Flashcards and the other study tools ([DESIGN_PROPOSAL §4.12](DESIGN_PROPOSAL.md#412-study-tools)). The approved screen shows Flashcards under School; it **moves** to Study and appears in one group only | P |
| Insert, use | drag into the page, or Enter to insert below the caret; a click inserts too (P) | V |
| Format | text style and list type of the current block | V |
| Style | paper (2 × 2 buttons, 84 high, radius 14, chosen: 2 px `ink`), page width | V |
| Info | lesson, homework from this page, exam, outline, pages that link here, actions | V |

States: nothing selected: the page's own summary (Today: next lesson; timetable: month; exams: revision week), never an empty panel; loading keeps the head; a deleted item closes the panel with a toast (P). It opens docked on wide windows (V as drawn) and remembers being closed (P). Unsaved form input survives a click elsewhere (P). Keyboard: F6 cycles the regions; tabs as §8.9; Esc closes an overlay, not a docked panel.

### 8.15 Checkbox, progress, small controls

| Control | Specification | Mark |
|---|---|---|
| Checkbox | 18 × 18, 1.5 px `edge`; **round for a task or topic, square (radius 5) for a checklist line, a step or a consent**; on: `btn` with a white tick; hover: `ink` outline on `ink-soft`. Clickable area at least 24 × 24, usually the row (P) | V |
| Progress bar | 6 high, radius 3, track `sel`, fill `btn`; always beside its number in words | V |
| Segments (topics, steps) | 6 high, radius 3, 4 apart, one per topic; more than 10 topics use the bar (P) | V |
| Ring | 23 px, stroke 3 of 24, track `sel`, progress `btn`, a dot of the subject's colour in the middle; a break: `edge` | V |
| Limit bar (absences) | 8 high; fill `edge`, `changed`, `red`; the limit is a 2 × 16 line in `text`; always with percent, icon and words (§8.24) | V |
| Grade scale | 4 high track, 12 px dot in `btn`; the average stands beside it (§8.23) | V |
| Switch | 40 × 24, knob 18, `btn` on, `edge` off; always beside a label; `role="switch"` | on V, off P |
| Text field | 36 high, radius 10, `card`, 1 px `edge`, 14 px, label above it; error: 1 px `red`, icon and sentence under it | P |

In dark, `btn` on its track is only 2.2 – 2.7:1. That is allowed because the number is always written beside it; a bar without its number is not allowed.

### 8.16 Tooltip, toast, dialog (none is drawn)

| Component | Specification (all P) |
|---|---|
| **Tooltip** | `float`, radius 10, padding 5 9, 12 px, name and key cap; after 500 ms, at once when moving between neighbours, at once on keyboard focus; stays while hovered; Esc hides it. Every icon-only button has one. It never holds the only copy of information |
| **Toast** | bottom centre of the page area, 16 above the edge (and above the reading bar); `float`, radius 16, 44 high, at most 420 wide; icon, sentence, one action ("Undo"). 8 s with an action, 4 s without; waits while hovered or focused; one at a time. `role="status"`; reachable with F6 while shown. Undo also works with its key |
| **Dialog** | centred, `float`, radius 24, padding 24, 440 wide (560 for the AI send preview), over a scrim `rgba(16,18,26,.28)` light, `rgba(0,0,0,.5)` dark; title 17 px, text, buttons at the right with the primary last. Used only to confirm a loss, to send data out, or for a short form that has no place. Focus starts on the safe action; Tab stays inside; Esc is Cancel; the window behind is `inert` |

**Before a program, script or shortcut is opened** (P): the system's own dialog ([SECURITY §5](specs/SECURITY.md#5-filesystem-links-attachments)) with one sentence, "*name* is a program. Open it?", and the buttons Cancel (focused), Show in folder, Open. The drawn dialog is not built: the page may not answer this question.

### 8.17 Sign-in card

Structure chosen by the owner ([DECISIONS.md](DECISIONS.md), 2026-12-30): a centred translucent card over a soft sky backdrop, one primary action, quiet secondary links. Scene, icon, wording and drawing are our own.

| Part | Specification | Mark |
|---|---|---|
| Scene, light | 180° `#AEC3F3` 0 %, `#CFDBF7` 45 %, `#F0F3FB` 100 %; four floating sheets of squared and ruled paper with a printed dot shade | V |
| Scene, dark | 180° `#0D1434` 0 %, `#151C42` 50 %, `#1D2246` 100 %; the same sheets in blue | V |
| Card | 588 wide (never wider than the window), at least 663 high, radius 36, padding 100 24 30, `blur(22px) saturate(1.3)`, 1.5 px `glint` | V |
| Card fill | light 180° `rgba(222,231,251,.66)` to `rgba(244,246,253,.80)`; dark `rgba(30,38,80,.70)` to `rgba(26,31,62,.82)` | V |
| Card shadow | `0 0 0 1px rgba(52,78,150,.10), 0 24px 60px rgba(40,60,130,.20), 0 4px 14px rgba(40,60,130,.08)` | V |
| Solid variant | card `#EFF3FD` on `#D3DDF6`; dark `#1C2247` on `#0F1430` | V |
| Icon tile | 60 px, turned −4°, 30 above the edge | V |
| Controls | 320 × 41, radius 10, 15 px, weight 600, 8 apart | V |
| Field | light `rgba(52,78,150,.10)` with border `rgba(52,78,150,.17)`; dark `rgba(200,212,255,.09)` and `.18` | V |
| Focus of the field and of the active code box | 2 px `ink`: 6.09:1 light and 6.33:1 dark on the card, at least 5.09:1 against the field. The concept draws `btn`, which is only 2.64:1 and 2.12:1 in dark: do not build that | P |
| Field border | 1.27:1 light, 1.56:1 dark as drawn. **Build the border in `edge`** (3.75:1 light, 3.91:1 dark on the card; 3:1 needed, WCAG 1.4.11) | P |
| Continue, ready | `btn`, white | V |
| Continue and Sign in, not ready | **truly disabled**, as in the concept: the native `disabled` attribute, no focus, no click, no action. Fill `#9DB3F5` with white (dark `#3C4F9E` with `#C6D0FA`). White on the light fill is 2.06:1; WCAG 1.4.3 exempts inactive controls, and the exemption holds **only while the button cannot be operated** | V |
| Providers | outlined, mark 19 px, "Continue with Google", "Continue with Apple". The drawn letters stand in for the providers' own marks, which must follow their brand rules (P) | V |
| Code | six boxes 46 × 54, radius 12, 8 apart, 22 px tabular | V |
| Age box | "I am 18 or older. Optional. Unlocks the Google AI features. Everything else works without it."; never ticked in advance | V |
| Legal line | 12.5 px, two underlined links | V |
| Under the card | **Use Tabula without an account**, always visible, in every state | V |

| State | What changes | Mark |
|---|---|---|
| Start | field empty, Continue not ready | V |
| Email typed | Continue ready | V |
| Sending | spinner and "Sending the code"; providers disabled at 55 %; **the card does not change size** | V |
| Code | title "Check your email", address with "Change email", six boxes, "Sign in", "You can also open the link in that email on this computer", new code after a visible wait | V |
| Wrong or expired | boxes in `red`, icon and sentence, **Send a new code**, password link; `role="alert"` | V |
| Password | field "Password", **Sign in**, "Forgot password?", back to the code | P |
| Waiting for the browser | "Finish in your browser", **Open again**, **Cancel**; after a cancel the start state with "Sign-in was cancelled" | P |
| Offline | one line above the field: "You are offline. Tabula works without an account."; Continue and providers disabled | P |
| Signed in | the card is replaced by the next onboarding step or by the place the student came from | P |

Because the disabled button cannot explain itself, the field does: it has a visible or programmatic label, and Enter with an empty or malformed address shows "Type your email address" under it (P). Continue becomes ready with the first plausible address, not only after leaving the field (P). The six boxes are one field for assistive technology, accept a pasted code and the system's one-time-code autofill, and submit by themselves when complete (P). Keyboard: order follows the picture; Enter in the field runs Continue when it is ready.

### 8.18 Timetable tiles

**Header row of the page:** "+" tile, week as the title, previous, **Today**, next, Week A / B, Periods / Times (V).

| Period grid | Specification | Mark |
|---|---|---|
| Table | days as rows, periods as columns; day column 48; gap 4; header 42 high with number 15 px and start time 12 px | V |
| Tile | height from 68 to 132, filling the window; radius 11; padding 8 4 7 11 (6 6 5 10 below 1180) | V |
| Content | emoji 16 px top left; badge top right; code 15 px bold, room and teacher 12 px at the bottom | V |
| What goes first | teacher (below 1180), then room, then emoji (P); code and colour always stay | V |
| Double lesson | one tile over two columns | V |
| Free period | `hover` fill, empty; on hover or focus a dashed 1.5 px `edge` outline and "+" | V |
| Legend | one 12 px line under the grid, naming every sign in use | V |

| Time-based week | Specification | Mark |
|---|---|---|
| Columns | hour column 50, days equal, hairlines per hour and day; day head 15 px, today's number filled | V |
| "Due" row | above the hours: homework of the day as due bars; several collapse to "+2" (P) | V |
| Event | position and height from the clock; radius 9, padding 6 26 4 12, 3 – 4 from the lines; name 13 px, then time and room | V |
| Hour height | fills the window, at least 500 for the whole day; a day that does not fit scrolls | V |
| Overlap | two lanes; a third shows as "+1" (also in the period grid) | P |

| State of a lesson | Look | Mark |
|---|---|---|
| Past, current | §4, §5 | V |
| Selected | 2 px `ink` outline, 1.5 away; the inspector shows it | V |
| Changed | round 21 px badge with the change icon in `changed`; the same icon under the day's name | V |
| Cancelled | past look, dashed outline, text struck through, × badge in `red` | V |
| Homework due, extra lesson | badge with the task or "+" icon | V |
| Only in week A or B | the letter in a small outlined square | V |
| Exam, absent | badge with the cap or the absent icon | P |
| Several badges | one, in the order cancelled, absent, exam, homework, changed, extra; the rest in the inspector | P (mobile order; "extra" added) |

Tile colour **Soft** is drawn as the default and **Full** as the other option (both V); where the choice lives is open ([DESIGN_PROPOSAL §11](DESIGN_PROPOSAL.md#11-open-choices-for-the-owner)).

Keyboard: `grid`; arrows move, Enter opens the notes, Space shows the lesson in the inspector, Enter on a free cell adds; the accessible name says subject, day, period, room and every state ("Matematika, Thursday, period 2, room 118, room changed").

States: no timetable: §7 empty with "Set up my timetable"; holiday: the day's row says its name instead of tiles; week without lessons: one sentence over the empty grid (P).

### 8.19 Tasks and the board

| Part | Specification | Mark |
|---|---|---|
| Quick add | card with a 2 px `ink` ring while in use: "+", text 15 px, a row of chips (subject, due, type) and **Add task**; at rest one line without chips (P) | V |
| Row | 39 high, radius 12: checkbox, title at weight 500, steps "2/5", page icon if written in a note, subject 186 wide, due 80 wide at the right | V |
| Group head | status pill and count: Overdue, Today, Tomorrow, This week, Later, No date | V; "No date" P |
| Overdue | "1 day late" in `red`, weight 500 | V |
| Done | tick, line through, `pencil`; leaves after the undo toast | first V, rest P |
| **Board** | up to 4 columns, 12 apart, radius 18, padding 9; column tint: overdue 7 % `red`, today 8 % `ink`, others `hover` | V |
| Board card | `card`, radius 13, padding 10 11; title may wrap; 12 px line with emblem, due, steps; selected: 2 px `ink` | V |
| Board columns | Overdue, Today, This week, Later; "Add task" at the end of each except Overdue. A card dropped on a column changes its due date; Overdue accepts nothing; the same from the keyboard with "Move to…" | columns V, behaviour P |
| Narrow | below 860 the board scrolls column by column; below 600 it becomes the list | P |

States: empty: "Nothing to do" with quick add in focus; all done: "All done for today"; filtered to nothing: "No tasks match" and **Clear filter** (P). Keyboard: ↑ ↓, Space completes, Enter opens in the inspector, N new, Delete with undo.

### 8.20 Lesson countdown

**Decided by the owner on 2026-12-30** ([DECISIONS.md](DECISIONS.md)): a row at the foot of the sidebar, above "Saved locally". It shows the subject, a thin progress line and the minutes left. It only informs: **no hover card, no menu, no click action.**

| Part | Specification | Mark |
|---|---|---|
| Place | between the sidebar's list and its footer, fixed, never scrolling with the list; 12 from the sidebar's edges | V |
| Frame | a `line` hairline above; the footer's own hairline below; padding 9 9 11; 48 high in total; no fill, no radius, no shadow | V |
| Emblem | 18 px, at the left, 10 before the text | V |
| Name | subject name, 13 px, weight 500, `text`, one line with an ellipsis | V |
| Minutes | at the right on the same baseline, 13 px, weight 500, `pencil`, tabular: "25 min" | V |
| Progress line | under name and minutes, 5 below them, as wide as both; 3 high, radius 2, track `sel`, fill `btn`; shows the part of the lesson that has passed | V |

| State | Look | Mark |
|---|---|---|
| **Lesson** | as above | V |
| **Last five minutes** | the minutes in black, weight 650, on the yellow highlighter shape (padding 1 6, reaching 5 past the edge so that the digits stay in place); nothing else changes | V |
| **Break** | cup icon in `pencil` in an 18 px box instead of the emblem, "Break", minutes until the next lesson, progress fill in `edge` | V |
| **Outside lesson time** (before school, after the last lesson, free day, no timetable) | the row is absent and its height goes back to the list | P |

**Making room.** The row has its own height and never covers anything. While it is shown the subject list folds: the first subjects, then a row "⋯ 5 more" with the number that is hidden (V: seven and "5 more" at 900 px height). P: the list folds only as far as needed to keep Starred and Years in view, never below three subjects; the open or current subject is always among those shown; "N more" is an ordinary focusable row that unfolds the list, which then scrolls; it stays unfolded until the app is closed. The fold changes only when the row appears or disappears, and waits while the pointer or the focus is in the sidebar.

**Sidebar collapsed, or an overlay that is closed (below 860):** a 16 px ring (`btn` on `sel`; in a break `edge`) and the minutes at 13 px stand beside the sidebar button, without the name; in a break "Break 10 min"; in the last five minutes the same yellow shape (V). Below 600 the word "Break" is dropped, leaving the ring and the minutes (V, built); the accessible name keeps it. When the overlay opens, the row takes over again (V).

| Behaviour | Rule | Mark |
|---|---|---|
| Update | once a minute, on the full minute of the clock, and at once after sleep or a changed timetable. Minutes are rounded up, so the last one reads "1 min" | P |
| Motion | none: the line and the ring step. Nothing blinks or fades, so reduced motion needs no variant | P |
| Interaction | not focusable, no pointer cursor, no hover look, no tooltip | P |
| Accessible name | one text: "Slovenský jazyk a literatúra, 25 minutes left, ends 10:45" (V, built), in a break "Break, 10 minutes until Biológia" (P); emblem, line and ring are hidden. `role="timer"`, which stays silent | V where not marked |
| Announcement | one polite `status` message when a lesson or break begins ("Biológia, until 11:40"); never for minutes or for the last five | P |
| Hidden | in focus mode, in full screen, and when "Show lesson countdown" is off in Settings (on by default) | P |

Considered and not chosen: a dark island or a glass pill in the title bar, a plain ring there, a row under "New page", minutes inside the Today row, a floating pill under the page.

### 8.21 Study tools and read-aloud (not drawn)

Placement: [DESIGN_PROPOSAL §4.12 and §4.13](DESIGN_PROPOSAL.md#412-study-tools). Everything here is P and uses the parts above.

| Component | Specification |
|---|---|
| Quiz, mind map or audio block in a note | card, radius 14, `card`, 1 px `line2`, like the homework block: icon 20 in `ink`, title, one line of state, one button |
| Quiz session | page sheet, one question in the 640 column; answers are full-width outlined buttons, at least 44 high, radius 12; right: tick, "Right", 2 px `ink`; not yet: ×, "Not yet", 2 px `red`; explanation in a callout; segments and "4 of 10" at the top |
| Flashcard review | the same column; question, **Show answer**, then four equal buttons with grade, next interval and key |
| Mind map | outline in the note; the drawing in the page sheet, read-only, nodes as `card` with 1 px `line2`, the root with the subject's edge; zoom buttons as an icon group; the outline is its text alternative |
| AI-written page | §8.12's sheet; a bar of the application, 44 high, with a hairline, above the locked frame. The frame never touches the sheet's edge and cannot look like the bar |
| Locked feature | visible, with a tag "Ultra" or "18+", one sentence, no blur, no picture of a result |
| Reading bar | `float` glass, 44 high, radius 22, bottom centre of the sheet, 16 above its edge: previous sentence, play or pause, next, speed, voice, close; the sentence being read has `ink-soft` behind it (never yellow) |

### 8.22 Icons

Lucide shapes and the mobile hand-drawn set, 24 px grid, stroke 1.75, round caps and joins (V); 14, 16, 17, 18, 20 px (V). One concept, one icon, everywhere. Icons take the text colour; only a subject's emoji has its own colours. Names and licences: [DESIGN_LANGUAGE §6](DESIGN_LANGUAGE.md#6-icons). New for §8.26 (A), Lucide names: `image`, `image-off`, `globe`, `circle-play`, `play`, `pause`, `volume-2`, `maximize`, `file-text`, `archive`, `presentation`, `film`, `music`, `app-window`, `external-link`, `folder`, `captions`, `refresh-cw`, `replace`, `download`, `cloud-off`, `undo-2`. Take the original drawings.

### 8.23 Exams and grades

APPROVED: build as drawn. **This section says how things look, not that their data exists;** what each part has today is in §8.25. Page head: "+" tile (new exam), title "Exams", view tabs, filter, **New ▾** (V).

**View tabs:** Upcoming (calendar icon, count), Past (tick), Grades (sort icon), as §8.9 (V). The chosen tab is part of the route (P).

**Common row** of this section and the next: emblem 34; name 15 px, weight 600; second line 12.5 px in `pencil`; padding 9 12, 12 past the text edge on both sides, gap 14, radius 18; hover `hover` (V).

| Upcoming | Specification | Mark |
|---|---|---|
| **Next exam card** | radius 22, 230 high (212 below 1180); left 1.6 parts with padding 20 24, right 1 part with the linked page in its cover, at least 220 wide | V |
| – head | emblem 46, title 21 px, "Thu 22 October, 3rd period, Lab CHE" in `pencil`; at the right the days left at 28 px, weight 700, and "Next exam" at 12.5 px | V |
| – progress | topic segments over the full width, then "3 of 5 topics ready. Next to revise: alkény." | V |
| – actions, at the bottom | primary **Revise** with the next topic's name, outlined **Open exam** | V |
| – variants | no linked page: as the lesson card without a page (§8.7). No topics: no segments, "No topics yet", primary **Add topics**. All ready: "All 5 topics ready", primary **Open exam**. Today or tomorrow: the word instead of the number | P |
| **Exam row** | date tile, common row with subject, period and room; segments 168 wide with "2 of 4 topics ready" or "Not started" at 12 px; days left at the right, 62 wide, weight 600 | V |
| Date tile | 54 × 54, radius 14, `card`, outline `line`; day 18 px, weekday 12 px | V |
| Groups | "In two weeks", then by month, as section headings | V |
| **Topic segments** | one per topic, filled from the left by the *number* ready, not by which ones; hidden from screen readers, because the words say it | V |

| Past and Grades | Specification | Mark |
|---|---|---|
| Past row | common row with exam and subject; date 86 wide at 13 px; result 112 wide: grade in a 30 × 30 tile (radius 9, `card`, 1 px `line2`, 15 px, weight 650) and its word; without a grade the link **Add grade** | V |
| Grades, line above | "All grades count the same. 1 is the best, 5 the worst." in `pencil`, 13 px; it must state the real rule and scale | V, second half P |
| Grades row | common row with one line; the single grades as 24 px tiles (radius 7, `sel`, 13 px) in 130; scale 120 × 4 with a 12 px `btn` dot and 2 px `card` ring; average 62 wide, two decimals | V |
| Many grades | the newest that fit, then "+3" | P |
| Credits | only when a subject of the timetable has some: under the name in the row "6 credits, Earned"; in the side panel, as the average, "Credit-weighted average" and "Credits earned" with "9 of 25". Built 2027-01-02 without a drawing; the owner has not seen it yet | P |
| Below 1180 | the scale is left out | V |

| One exam (page) | Specification | Mark |
|---|---|---|
| Head | back link "‹ Exams"; emblem 46 and title 34 px; fact chips: subject, date and period, room, kind | V |
| **Topics** | heading with "3 of 5 ready" and a quiet **Add topic**; row: round checkbox, topic, "Revised on Sunday" or "Not revised yet", chip of the linked page. **A ready topic is ticked but not struck through** | V |
| **Revision plan** | heading with "Fits around your lessons and other exams"; row: date tile, what, time and length, "⋯" | V |
| Not planned; exam over | "No revision planned" with **Plan revision**; an exam that is over shows its result where the days were | P |

| Inspector | Content | Mark |
|---|---|---|
| Exams | "Revision this week" as task rows; the month with a 14 × 4 mark in the subject's colour under each exam day, today filled; the exams of the month as a key; "Average" at 26 px with what it is the mean of | V |
| One exam | days left at 30 px, "until Bunka", segments and words; Practise (flashcards with the number due, **Review**); Earlier in the subject; actions | V |

Empty (P): "No exams yet" with **New exam**; "No past exams"; "No grades yet" with **Add grade**. Keyboard: ↑ ↓ between rows, Enter opens; Space ticks a topic; the tabs as §8.9 (P). A row reads as one sentence: "Bunka, Biológia, Tuesday 27 October, 4th period, 3 of 5 topics ready, in 14 days" (P). Letters drawn beside inspector actions are not shown (§8.11).

### 8.24 Absences and catching up

APPROVED: build as drawn. **Look, not data:** see §8.25. Page head: "+" tile and **Add absence** (both, as drawn), title "Absences", view tabs **By subject** and **Missed lessons** with their number, term switch (V).

| By subject | Specification | Mark |
|---|---|---|
| **Summary** | three numbers in a row, 34 apart: missed lessons, excused, waiting for a note; 26 px, weight 700, label 13 px in `pencil`; no boxes. The approved exception of §10 | V |
| **Warning card** | card, padding 13 16: `stop` icon 20 in `red`, "Chémia is over your 25 % limit", a second line that sends the student to the teacher, **Catch up**. Shown only when a subject is over | V, last sentence P |
| Several over | the worst one, and "and 2 more" | P |
| **Subject row** | common row with "4 of 12 lessons missed"; limit bar 150 × 8 (90 below 1180); percent 44 wide, weight 600; state 172 wide (158 below 1180) with icon, 13 px | V |
| Bar | the limit line stands in the middle; the fill is missed ÷ limit, half the bar at the limit, and ends at the full width | V |
| Order | nearest to the limit first | V |
| Line below | "The line on each bar marks the limit. Percentages count lessons held since 2 September." | V |

| State of a subject | Bar | Icon and words | Mark |
|---|---|---|---|
| Below the limit | `edge` | ring with tick, "3 more allowed", `pencil`. Proposed to the owner instead: "3 more before the limit", because "allowed" sounds as if the school permitted it ([DESIGN_PROPOSAL §11](DESIGN_PROPOSAL.md#11-open-choices-for-the-owner)) | V |
| Nothing missed | empty | ring with tick, "None missed" | V |
| Next one goes over | `changed` | triangle, "Next one goes over", weight 600 in `changed` | V |
| Exactly at the limit | `changed` | triangle, "At the limit" | V |
| Over | `red` | octagon with ×, "Over by 1 lesson", weight 600 in `red` | V |
| No limit set | no bar, no percent | "No limit set" | P |

`changed` and `red` words stand on the window or on `hover`, never on `sel` (§9.1). The words are about the student's own limit; nothing says what the school will do.

| Missed lessons | Specification | Mark |
|---|---|---|
| Day | section heading with the full date; at the right a tag with an icon: "Excused", or a triangle and "3 lessons need a note" | V |
| Row | common row with period and, if known, what was covered; state 132 wide at 13 px; button 88 wide | V |
| Catch-up state | "+ No page yet" with **Catch up**; page icon, "2 of 4 done", primary **Continue**; ring with tick, "Caught up", **Open**; "Nothing to do" without a button | V |
| More | quiet button "Show 12 earlier lessons" | V |

**Catch-up page** (V): back link "‹ Missed lessons"; a sheet with `paper`, radius 24, `lift`, padding 18 40 26 (14 26 22 below 1180); title 32 px; chips for subject, lesson and "You were absent"; "Catch up, 2 of 4 done" with segments; four steps with **square** checkboxes, each with a second line and, where it exists, a chip to the page or task; "Notes from the lesson" as ordinary note text, 16 px, at most 64 characters wide. It is a note: slash menu and handles work as in §8.12, and the formatting bar appears when the text has the focus (P: not drawn).

| Inspector | Content | Mark |
|---|---|---|
| Subject | emblem, "4 of 12 lessons missed", the state in `red` with percent; the missed dates, "needs a note" in `pencil`; **Your limit** with **Change** and "Schools set different limits. Check yours."; actions: mark as excused, export for a teacher | V |
| Catch-up page | attendance of that lesson, **"Finishing this page does not change your attendance."**; the other lessons missed on that day with their state | V |

Empty (P): "No missed lessons" without a button. Tracking off: the page is not in the sidebar. Keyboard: ↑ ↓ between rows, Enter opens the subject in the inspector or the catch-up page, Tab reaches the row's button (P). A row reads as one sentence with its state (P).

**Limit as a number (P).** The records hold a limit as a number of lessons, not a percentage. The row then reads "4 lessons missed, 3 allowed", the bar and the words stay, the percent goes. "Next one goes over" and "At the limit" are then the same state: use **"At the limit"**. Without a limit: "4 lessons missed", no bar, no state.

**One row per subject and lesson type (P).** A subject with lectures and labs is counted and limited per type: two rows, the type after the name ("Biológia, Lab"). A subject with one type shows no type.

**Counting overall (P).** The mobile apps can count one total instead of a limit per subject. It is the default for elementary and secondary schools, and it has no limit at all. The page then shows the number of missed lessons at the top, no warning card, and one row per subject with "4 lessons missed", without bar, percent or state; most missed first. The inspector shows the dates and no "Your limit".

### 8.25 What data the Exams and Absences screens have

Checked on 2026-12-30 against the core, the commands of `feature/shell`, and [DATA_MODEL](specs/DATA_MODEL.md). **Do not fake a value:** a part without data is left out, or disabled with its reason. "Batch 2" is the second set of commands, in progress on `feature/edit-commands-2` and not merged.

| Status | Meaning |
|---|---|
| **Ready** | stored or computed, and the interface receives it |
| **Not delivered** | the data exists, but no merged command gives or changes it |
| **Specified only** | described in a specification; no code has it |
| **No data** | nothing stores or specifies it: needs a decision |

| Exams: drawn element | Status | Detail |
|---|---|---|
| Title, subject, date, start time, room, kind, days left | **Ready** | `ExamView` |
| Period number of an exam ("3rd period") | Not delivered | must be derived from the start time and the bell schedule |
| Next exam, groups by month, past exams | **Ready** | `Exams`; "In two weeks" is formed from the days left |
| Add, edit, delete an exam | **Ready** | with undo |
| Mark an exam as over; enter, edit, delete a grade | Not delivered | in the core; batch 2 |
| Topics as a list | **Ready** | plain texts; edited in the exam's form |
| **Topic tick, "3 of 5 topics ready", segments, "Next to revise", "Revised on Sunday"** | **Specified only** | `examTopicCheck`, DATA_MODEL §3.3. No crate and no command has it. The mobile apps have no ticks |
| Page chip on a topic | **No data** | a page can be linked to an exam, not to one topic |
| Linked page on the next-exam card | Specified only | page links; notes are not started |
| "Revision this week" | **Ready** | the task list already delivers study sessions |
| An exam's own revision plan, and planning it | Not delivered | sessions and the planner are in the core; batch 2 |
| "Set reminder" on an exam | Not delivered | the core stores it; no merged command changes it |
| Flashcards, number due, **Review** | Specified only | [FLASHCARDS](specs/FLASHCARDS.md), not started |
| Grades and averages | **Ready** | weighted averages, computed by the core |
| Grade beside a past exam | Not delivered | the grade record names its exam; the view given to the interface does not |
| Grade words, best and worst, position on the scale | **No data** | grades are plain numbers; no scale is stored |
| "All grades count the same" | – | untrue as soon as a weight differs: show the sentence only when all weights are equal, otherwise "Grades are weighted" |

| Absences: drawn element | Status | Detail |
|---|---|---|
| Number of missed lessons, in all and per subject and lesson type | **Ready** | `AbsenceSummaryView`, computed by the core |
| **Lessons held ("of 12"), percent, "since 2 September"** | **No data** | the core counts missed lessons only. The number held could be computed from the timetable; nobody has specified how cancelled and extra lessons count |
| Limit as a **number** per subject and lesson type; under, reached, over and by how many | **Ready** | `AbsenceLevel` and `difference` |
| Limit as a **percentage** ("Warn me at 25 %") | **No data** | needs the lessons held |
| Change the limit | Not delivered | for all and per subject; batch 2 |
| Counting overall, and the choice of it | Not delivered | stored in the settings; the summary does not say which way counts. Batch 2 reads and changes the settings |
| Term switch | Not delivered | the summary covers the period of the settings only and takes no term |
| **Excused, waiting for a note** (two of the three large numbers, the day's tag, "Mark as excused") | **No data** | an absence record only means "missed", on mobile too |
| Missed lessons by day | Not delivered | records exist; batch 2 lists date, subject and type. The period number needs the lesson of that day |
| Mark and unmark a lesson as missed | **Ready** | with undo |
| Catch-up page, its four steps, "2 of 4 done", "What was covered", "Caught up" | Specified only | page role and state in DATA_MODEL §3.2; belongs to notes, not started |
| "Nothing to do" | **No data** | no way to say that a lesson needs no catching up |
| Export for a teacher | **No data** | not specified |

### 8.26 Pictures, files and embeds in a note

Drawn and approved by the owner on 2027-01-01. **Built:** pictures, files, sound and video (N13, [review](reviews/2027-01-01-media.md)); link cards, websites and online videos (N14, [review](reviews/2027-01-01-embeds.md)). Behaviour, limits and what is stored: [EDITOR §2.4 and §2.5](specs/EDITOR.md#24-websites-and-online-videos-embedblock). Movement: §3.5. Every component here is **new**; it reuses the card, menu, toolbar, chip and progress bar above.

**Shared by all**

| Part | Specification | Mark |
|---|---|---|
| Space | 10 above and below the block; the block's "+" and dots align with its upper edge | A |
| Selected or focused | 2 px `ink`, 3 px away, following the radius | A |
| Width handle | upright pill 10 × 48, radius 6, `btn`, 2 px white ring, shadow `0 1px 5px rgba(10,14,40,.45)`; in the middle of the side edge. Clickable area 28 × 72. Shown on hover, when selected and on its own focus | A |
| Where the width handle stands | on the side that is free: right when the block is at the left, left when at the right, both when centred. So the edge stays under the pointer | A |
| Height handle | the same pill lying down, 56 × 10, in the middle of the lower edge; clickable 80 × 28 | A |
| Number while dragging | pill in `btn`, white, 28 high, 13 px, weight 600, tabular, 14 from the lower right corner: "60 %", "320 px" | A |
| Guides while dragging a width | dashed lines at 25, 50, 75 and 100 % with their numbers above; the one that caught is 2 px `ink`. It catches within 1.5 % | A |
| File sheet | 38 × 46, `card`, outline `line2`, radius 5, upper right corner folded (12 px); inside, the icon of the kind (17 px, `ink`) and the ending in capitals (11 px, weight 700), left out when longer than four characters. Hidden from screen readers, because the name says it | A; the long ending P |
| File sheet, a place kept | dashed 1.5 px `edge`, no fill, icon and ending in `pencil`: while copying and while waiting for sync | A |

**Picture**

| Part | Specification | Mark |
|---|---|---|
| Picture | radius 12, a 1 px `line` inside its edge, no shadow; the same in both themes | A |
| Height when inserted | A picture that would stand higher than 640 px gets, when it is put in, the `width` that makes it 640 high (3:4 in the full column: 75 %). "Natural size" removes it. The student can enlarge it afterwards | P |
| Caption | 14 px, `pencil`, 9 below, as wide as the picture and aligned like it | A |
| Empty caption | nothing is shown, also when the picture is selected. **Caption** in the bar or the menu opens a text field (§8.15) under the picture with "Add a caption" | A |
| Side by side | two pictures stand side by side only in the cells of a table. There is no row of pictures | A |
| **Picture bar** | only when the picture is selected: like the formatting toolbar (40 high, radius 14, `float`) with `pop`, 13 above the picture, centred or flush with the picture's side; never outside the column. Below the picture when there is no room above; when neither edge of the picture can be seen, 12 inside the visible part (P) | A; below P |
| – contents | **Describe** and **Caption** with words; align left, centre, right (on: `ink` on `ink-soft`); the size with a chevron; Replace, Save a copy, "⋯"; Remove | A |
| – size menu | 214 wide: Quarter 25 %, Half 50 %, Three quarters 75 %, Full width 100 %; Natural size | A |
| – "⋯" menu | 262 wide: Show larger, Show in folder; insert above, below; Copy link to block, Duplicate, Move to another page | A |
| Describe | popover 330 wide, radius 20, padding 14: "Describe this picture", a text field, "Read aloud by a screen reader. Not shown in the note." | A |
| Larger | fills the page sheet on `card`; the picture with 28 at the sides, its caption below; at the upper right Save a copy, Open in another program, Close; a dialog named "Larger picture"; the focus starts on Close, Tab stays inside, Esc and Space close it, and the focus goes back to the picture | A |

**File card**

| Part | Specification | Mark |
|---|---|---|
| Card | 66 high, as wide as the column, `card`, radius 14, 1 px `line2`, `lift` (hover `pop`), padding 10 8 10 14, gap 13 | A |
| Contents | file sheet; name with its real ending, 15 px, weight 600, one line; kind and size, 13 px, `pencil`; **Open** in `ink` (clickable 28 high); "⋯" | A |
| Arrow beside Open | means "opens outside Tabula". PDF and ZIP look the same as long as both open in another program; a kind that opens inside Tabula loses the arrow | A |
| "⋯" menu | 262 wide: Open, Show in folder, Save a copy; Copy link to block, Duplicate, Move to another page; Delete | A |

**Sound and video files**

| Part | Specification | Mark |
|---|---|---|
| Video | the picture with radius 12; while paused a round play button, 68 px, in its middle; controls **on** the picture | A |
| – controls | bar in `media-bar`, 40 high, radius 14, 12 from the edges: play, position, "0:42 / 2:15", volume, full screen; track 6 high, white on white at 32 %, 12 px dot, clickable 24 high; focus on a control of the bar: 2 px white | A |
| – while it plays | the bar goes after 2 s without the pointer and comes back with the pointer, the focus or a pause | P |
| – name line | below, 36 high, 13 px: film icon, name at weight 600, kind and size, **Open** (clickable 28 high), "⋯"; its "⋯" menu is that of a file, with **Size** after Save a copy: the size menu of a picture (P) | A |
| Sound | card as above: round button 42 px in `btn`; name with kind and size; position, track (6 high, `sel` and `btn`, 12 px dot, clickable 24 high) and length; speed as a 28 px pill; "⋯" | A |
| Narrow | at a block narrower than 600 the kind and size of a sound go; the name stays | P |

**Link card, website, online video**

| Part | Specification | Mark |
|---|---|---|
| Link card | card as above: our own sign, 22 px in `ink`, on a 46 px `nested` square (radius 12), a play sign for a known video site, else a globe; title 15 px, at most two lines; host and path, 13 px, one line; arrow; "⋯", whose menu is as for a website, with Show as page in place of the three heights (P) | A |
| Website and online video | one card, no padding: bar on top, the frame below it without a gap | A |
| – bar | 44 high, hairline below: sign, title 14 px at weight 600, host 13 px; **Open in browser**, **Show as card**, "⋯". Always visible, so the address of a foreign page can always be read | A |
| – bar, narrow | the words "Open in browser" go and its icon stays: drawn below 860 of window; **build at a block narrower than 600**, because the block can also be narrow in a wide window | P |
| – "⋯" menu | 262 wide: Open in browser, Copy address, Refresh title; Smaller, Larger, Automatic height; Turn into, Duplicate, Move to another page; Delete | A |
| Menu after pasting an address | 300 wide, slash rows, 6 under the link: **Embed** "The page itself, in your note", **Link card** "Its title and address", **Plain link** "Keep the text as it is" with a tick; footer "↓ Choose", "Esc Keep the link" | A |
| `/embed` | panel 344 wide, padding 14: "Address of a website or video", a text field, "Nothing is loaded before you choose.", **Link card** and, as the primary, **Embed** | A |

**States.** A block takes its final size at once and keeps it. One exception: a video has no stored dimensions, so its place changes once when its metadata arrives.

| State | Look | Mark |
|---|---|---|
| Picture loading | `nested` in the final size with the caption; after 300 ms a spinner | A |
| Picture waiting for sync | dashed 1.5 px `edge` in the final size, `cloud-off` icon, "Waiting for sync", "This picture is still on another computer." | A |
| Picture that can't be shown | `nested` in the final size: "This picture can't be shown", "The file is still in your note.", **Open** | A |
| Picture above 100 megapixels | file card, and under it "Too large to show in the page (142 megapixels)." The same for a picture above 200 MB and an SVG above 10 MB: the reason then names the size | A |
| File copying in | the card at its final height: dashed sheet, "Copying, 148 of 412 MB" and the progress bar on one line, × instead of Open and "⋯". A dropped picture is visible at once, with a 6 px bar on its lower edge | A |
| Several files | one card each, in their order; those not begun say "Waiting" | A |
| File refused | card with the warning icon in `red`, the name, one reason and **Dismiss**; it is not part of the note | A |
| File waiting for sync | dashed sheet, "Waiting for sync, 3.2 MB"; Open is unavailable with its reason (§7) | A |
| Video this computer can't play | the plain file card, no error | A |
| Checking an address | spinner and "Checking…" behind the link, 13 px | A |
| Website refuses, or gives no answer | link card, and under it one quiet line, 13 px with the `info` icon; without an answer also **Show as page** | A |
| Offline | link card with the tag "You're offline" and its icon | A |
| Loaded only on a click | link card with an outlined **Load** | A |
| Website loading | bar and full height at once, frame in `nested`, spinner in the bar | A |
| Website wants to open another one | the bar says "This page wants to open *host*", **Open**, **Not now** | A |
| Address that can't be used | card: link icon in `red`, "This link can't be shown", the stored text, **Copy** | A |
| Inside the website | 2 px `ink` inside the frame instead of around the block, drawn over the frame, without taking the pointer; the bar says "You're in the page. Tab past its end to leave." and **Leave** | A |

**Drop place**

| Part | Specification | Mark |
|---|---|---|
| Line | 4 high, radius 2, `btn`, as wide as the column, between the two blocks; a 14 px ring at its left end; at its right end a label in `btn`, 28 high, 13 px, weight 600: "Picture lands here", "2 files land here" | A |
| Sheet | 2 px `ink` around the page sheet while a file is over it | A |
| Under the pointer | a small `float` card, radius 14, with the picture (62 wide) or the file sheet, the name, and the size or "and 1 more"; turned −2°. When the system draws its own picture of a dragged file, that one stays and ours is left out | A, last sentence P |
| Over a website | the frame is covered with `card` at 94 % and the words "Drops land beside this page", "The website never gets your file."; the line stands above or below the block, never in it | A |

Keyboard: [SHORTCUTS §4](specs/SHORTCUTS.md#4-editor). A handle is a `slider` with its value, for the width as for the height; the picture bar is a `toolbar` with one tab stop; each block is a group named "Picture: " and its description, else "Picture without a description"; "File: ", "Sound: ", "Video: " and the file's name. The caption belongs to the picture (`figure`, `figcaption`). "Copied", a refusal with its reason and "Waiting for sync" are announced politely, the progress is not. Tab from the selected block goes through its controls in their order, then to its handle, then on. Esc goes back to the block. In a table cell the Tab after the last handle goes to the next cell. Everything a drag does is also in a menu.

Not drawn: full screen, the volume control, the choice of the speed, the player on macOS, the blocks on the Cream, Subject tint and Dark papers, and under `forced-colors`. On a paper whose tokens switch (§8.12) the same tokens apply (P).

## 9. Accessibility

Target: **WCAG 2.2 AA**, in glass and solid, light and dark.

### 9.1 Contrast on glass

Text on glass is measured against the **worst backdrop**, not the average: the gradient sampled along its whole length, without and with the paper sheets and their lines, saturated as the blur does, then each layer on top. The lowest value counts (V, computed twice independently; pixels of four screenshots agree: secondary text on the light title bar is 5.78 measured, 5.73 computed).

| Surface | `text` | `pencil` | `ink` | `red` | `changed` |
|---|---|---|---|---|---|
| Light: window (`pane`) | 12.76 | 5.73 | 6.44 | 6.18 | 5.07 |
| Light: selected row on the window | 11.02 | 4.94 | 5.56 | 5.34 | **4.38** |
| Light: inspector | 14.45 | 6.49 | 7.29 | 7.00 | 5.74 |
| Light: menu over any colour or black | 13.39 | 6.01 | 6.76 | 6.49 | 5.32 |
| Light: page sheet | 16.58 | 7.44 | 8.36 | 8.03 | 6.58 |
| Light: `nested` | 15.01 | 6.74 | 7.58 | 7.28 | 5.96 |
| Light: tag on a hovered row | 10.06 | 4.51 | – | – | – |
| Light: overdue pill; the same on its board column | – | – | – | 5.03; 4.51 | – |
| Light: today pill; the same on its board column | – | – | 5.58; 4.99 | – | – |
| Light: sign-in card; its field | 12.07; 10.51 | 5.42; 4.72 | 6.09; 5.31 | 5.85; 5.09 | – |
| Dark: window | 14.42 | 7.61 | 8.16 | 7.20 | 9.19 |
| Dark: selected row on the window | 10.85 | 5.73 | 6.14 | 5.41 | 6.92 |
| Dark: inspector | 12.26 | 6.48 | 6.94 | 6.12 | 7.82 |
| Dark: insert row (`pill`) in the inspector | 8.14 | **4.30** | 4.61 | **4.06** | 5.19 |
| Dark: `nested` | 12.04 | 6.36 | 6.82 | 6.01 | 7.68 |
| Dark: tag on a hovered row | 9.15 | 4.83 | – | – | – |
| Dark: overdue pill; the same on its board column | – | – | – | 5.82; 5.14 | – |
| Dark: today pill; the same on its board column | – | – | 6.09; 5.21 | – | – |
| Dark: sign-in card; its field | 11.18; 8.99 | 5.90; 4.75 | 6.33; 5.09 | 5.58; 4.49 | – |
| Dark: menu over white content | 9.52 | 5.02 | 5.39 | 4.75 | 6.07 |
| Dark: active row of that menu | 7.13 | **3.76** | **4.04** | **3.56** | 4.55 |
| Dark: page sheet | 14.45 | 7.63 | 8.18 | 7.21 | 9.22 |

White on `btn`: 6.05 light, 4.82 dark. Black on `hl`: 16.01. White on `media-bar`: at least 8.09 over any picture, both themes.

Rules that follow (the first is drawn, the rest P): on a selected or active row secondary text uses `text`; coloured words there keep a coloured icon and take `text`; `changed` is never the colour of text on a selected row in light; on an insert row in dark, `pencil` and `red` colour icons only, never text; an error word never stands inside a sign-in field; a new backdrop or theme is accepted only if this table is recomputed and every pair used stays at 4.5, or 3 for large text, icons that carry meaning and control outlines. An automated test computes the table from the token file.

### 9.2 The rest

| Topic | Rule | Mark |
|---|---|---|
| Focus | visible on everything, 2 px, `ink`: 6.44 light and 8.16 dark on the window; never hidden under the title bar, the toolbar or an overlay (SC 2.4.11): sticky bars set `scroll-padding` | first V, rest P |
| Targets | at least 24 × 24, controls normally 30 – 32; a small drawing gets a larger clickable area | P |
| Never colour alone | see §7; check every screen in greyscale | P |
| Names | every icon button has a name equal to its tooltip; a tile, card or row reads as one sentence; emoji, covers and previews are hidden, because the name is beside them | V in the concept's markup |
| Structure | one `h1` per page; landmarks: navigation, main, complementary (inspector); skip with F6 | first part V, F6 P |
| Language | note text carries its own `lang`, separate from the interface | V |
| Live changes | saved, undo, search counts: `status`. Errors that block: `alert`. A running lesson speaks only at its change | P |
| Dragging | everything draggable has a command (SC 2.5.7) | P |
| Text size | zoom to 200 % without loss of content or function; there is no separate text-size setting, and a larger system text size is met with zoom | P |
| Motion, transparency, contrast | §3.5, §2.4, §2.5 | as marked there |

## 10. What is not allowed

A reviewer rejects these on sight.

- A second accent colour, a coloured sidebar, or a decorative gradient. **Approved and allowed:** the backdrop, the application icon, drawn pictures, the fill of the sign-in card, the fade at the end of a page preview and of the sidebar list.
- Glass on content: blurred cards, blurred rows, text directly on the backdrop.
- Yellow for warnings, favourites, badges or "new".
- Dashboards made of equal boxes with one big number each, and rows of big numbers over small labels. **One approved exception (owner, 2026-12-30):** the three summary numbers at the top of Absences. The rule stands everywhere else, and the exception is no precedent. Also not allowed: an icon in a coloured circle above every heading; three feature cards in a row.
- Cards inside cards. **Approved and allowed:** the linked page's cover inside the current-lesson card, and the same pattern in the next-exam card. Also not allowed: a card around a plain list; a border *and* a different fill to say the same thing.
- Decorative dots, sparkles, glows, "AI" gradients, emoji as interface icons (emoji belong to subjects).
- Letter-spaced capitals above headings; capitals for buttons.
- Slogans, greetings with exclamation marks, "Let's get started", jokes in empty states; more than one sentence where one will do.
- Badges and counters that only create pressure: streaks, red dots without a task behind them.
- Pop-ups at start, tours that block the page, upgrade cards in the sidebar or between list rows.
- Movement on hover, staggered entrances (except once at start-up, §3.5), animated numbers, shimmer.
- Placeholder text as the only label, unavailable controls without a reason (§7), icon-only buttons without a tooltip.
- Copies of another product: its artwork, icons, words or screens.

## 11. Values nobody has verified

| Open | Settled by |
|---|---|
| Cost of the blurred window on an integrated graphics chip (typing under 16 ms, memory under 250 MB) in WebView2 and WKWebView | measurement in the first shell build; the fallback is the solid variant |
| Whether each web view reports the system's reduced-transparency switch | test on Windows and macOS |
| Own title bar with a screen reader; the button area on macOS | test with Narrator and NVDA; look on a Mac |
| Emoji look: drawn with Windows' emoji font; macOS draws them differently | look on a Mac |
| Tooltip, toast, dialog, palette, empty and error states, onboarding steps, study tools, reading bar, everything below 860 px except the overlay sidebar | first implementation, reviewed on screenshots |
| Slovak and longer languages in every fixed width of §8 | text-expansion test |

## 12. Not yet specified

### 12.1 Open: do not invent

An implementer who reaches one of these **stops and asks for a specification**. What other sections say in passing about these items (for example that something can be dragged) is intent, not a specification.

| Open item | What is missing | Needed by |
|---|---|---|
| **Drag and drop** of blocks, rows and cards. Files dropped into a note are specified in §8.26 | what is lifted and how it looks; the insertion line; valid and invalid targets; scrolling at the edge; cancelling | insert panel, block handle, table rows, board, sidebar |
| **Editor blocks that are not drawn** | bulleted and numbered lists, headings 1 to 3 (one size is drawn), quote, code, formula, divider, toggle | the note, insert panel, [EDITOR §2](specs/EDITOR.md#2-block-families) |
| **Forms** | editing a lesson, a change on one day, a task, an exam, an absence, a grade, a subject; select, time field, radio choice, colour choice, validation and unsaved changes. The text field in §8.15 is a proposal only | inspector actions such as "Edit the change" |
| **Find in page** and replace; the search results page | the bar, its place, match marks, counts; result rows and filters | [DESIGN_PROPOSAL §5](DESIGN_PROPOSAL.md#5-finding-things) |
| **Reminders** | what the bell in the title bar opens; list, empty state, permission request | every screen |
| **Settings** (Updates and Spell-check are built in the look of the first settings page: cards with rows, one 15 px title above each card) | page layout, sections, rows; the settings named in this document have no place yet | §2.4, §8.3, §8.18, §8.20 |
| Recently deleted; "Earlier year" and sample-data banners | rows, restore, look of a banner | DESIGN_PROPOSAL §2, §4.10, §4.11 |
| Title bar of an inactive window | colours of text, buttons and window controls | custom decorations |

### 12.2 Keys

All keys this document names are in [SHORTCUTS](specs/SHORTCUTS.md), the only place that assigns them. Four are still marked proposed there: F2, Shift+↑ ↓, Backspace on a chip, and F6 for a toast.
