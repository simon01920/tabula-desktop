# Tabula Desktop design language: evidence and proposals

**Status: planning. Nothing in Tabula Desktop is implemented.** This document records what the Tabula mobile apps do and proposes how it should carry to a resizable desktop window driven by mouse and keyboard.

## How to read it

| Label | Meaning |
|---|---|
| (unlabelled value) | Read from mobile source code or a bundled file; path given |
| ESTIMATED | Judged from a screenshot; not measured |
| PROPOSED | A desktop decision; nothing to verify it against yet |

Paths are relative to the mobile repository (`tabula-app-ios`). `UI/` = `Packages/TimetableUI/Sources/TimetableUI/`, `CORE/` = `Packages/TimetableCore/Sources/TimetableCore/`. Files under `android/` are on its `android-port` branch.

## 1. Character

The identity is called "Exercise book" (`UI/Theme/DesignTokens.swift`): royal-blue ink, a red correcting pen, one yellow highlighter, on plain paper surfaces.

| Trait | Evidence | Desktop (PROPOSED) |
|---|---|---|
| Calm surfaces; depth by surface tier, no shadows or gradients | `UI/Theme/DesignTokens+SwiftUI.swift` | Same. A shadow only on floating layers (menu, palette, dialog), where no tier can separate them |
| Present moment first, then what is due, then the rest | Today screen, `App/Sources/Today/TodayRootView.swift` | Same order in the Today column |
| One hand-drawn signature element (NOW) | `UI/Components/NowMarker.swift` | Same; no other decoration |
| Plain sentences and relative time ("in 9 days") | Screenshots, ESTIMATED | Same; full date in a tooltip |

## 2. Colour

### 2.1 Semantic tokens (`UI/Theme/DesignTokens.swift`)

One colour, one meaning.

| Token | Light | Dark | Increased contrast, light / dark | Only meaning |
|---|---|---|---|---|
| ink | #2541B2 | #8EA2FF | #1A2F85 / #B4C2FF | Action and position: buttons, links, selection, progress, today |
| onInk | #FFFFFF | #000000 | same | Text on an ink fill |
| correction | #C62828 | #FF6961 | #A11B1B / #FF8F88 | Overdue, cancelled, destructive, now-line |
| onCorrection | #FFFFFF | #000000 | same | Text on a correction fill |
| changed | #B35C00 | #FFB340 | same | A changed value (moved time, other room); card surfaces only |
| highlighter | #FFE04A | #FFE04A | same | The present moment ("NOW"), nothing else |
| onHighlighter | #000000 | #000000 | same | Text on the highlighter |
| pencil | #6C6C70 | #A1A1A6 | #48484A / #C7C7CC | Secondary text that carries data |

Contrast minima in code: text 4.5, large text 3.0, non-text 3.0. Pro badge fill: ink at alpha 31/255.

Two inconsistencies to resolve, not copy: the status badge outline uses system orange / correction / system green for changed / cancelled / added (`UI/Components/SubjectBadge.swift`), not the `changed` token; the launch mark also uses the highlighter (no text on it).

**Desktop (all PROPOSED):** hover never uses a semantic colour (neutral tint only); focus ring and selection are ink; destructive menu items are correction plus an icon; `forced-colors` (Windows contrast themes) maps tokens to system colours while subject fills keep their colour and text.

### 2.2 Surfaces

| Tier | Light | Dark | Evidence |
|---|---|---|---|
| page | #F2F2F7 | #000000 | iOS system grouped background; `DesignTokens.swift` reference values |
| card | #FFFFFF | #1C1C1E | same |
| nested card | #F2F2F7 | #2C2C2E | same |
| secondary label | rgba(60,60,67,.6) | rgba(235,235,245,.6) | same; only 3.44:1 on white, so not for data |

Never grey cards on white. `correction` and `pencil` are tested only on these surfaces, not on grey system fills.

**Desktop:** the tiers become sidebar/toolbar = page, content and editor = card, table header and code block = nested card (section 8).

### 2.3 Light and dark

| Behaviour | Evidence | Desktop (PROPOSED) |
|---|---|---|
| Follows the system; no in-app appearance switch | `App/Sources/Settings/SettingsColoursView.swift` | Follow the system by default; add System / Light / Dark (the data model already has auto/light/dark) |
| Subject fills identical in both | `CORE/Theme/PalettePack.swift`, screenshots | Same |
| Dark ink is light, so text on it is black | `onInk` | Same |
| Increased-contrast variants for every token | `DesignTokens.swift` | Map to `prefers-contrast: more` |

## 3. Subject identity

A subject is a fill colour + an emoji or symbol + a short code + a name, the same everywhere.

### 3.1 Palettes (`CORE/Theme/PalettePack.swift`; pack ids are persisted)

| Pack | Tier | Twelve colours |
|---|---|---|
| classic | Free | #E53935 #FB8C00 #FDD835 #43A047 #00897B #00ACC1 #1E88E5 #3949AB #8E24AA #D81B60 #6D4C41 #757575 |
| ocean | Pro | #0B2545 #13315C #1B4965 #2A6F97 #168AAD #0F9D9A #52B69A #76C893 #61A5C2 #A9D6E5 #E9D8A6 #EE6C4D |
| sunset | Pro | #9B2226 #AE2012 #BB3E03 #CA6702 #EE9B00 #F4C430 #FFB4A2 #E5989B #B5179E #7209B7 #560BAD #3A0CA3 |
| pastel | Pro | #FFADAD #FFD6A5 #FDFFB6 #CAFFBF #9BF6FF #A0C4FF #BDB2FF #FFC6FF #B5E48C #BDE0FE #FFC8DD #E9EDC9 |

A subject may also take a custom colour.

### 3.2 Rules on a subject colour

| Rule | Source |
|---|---|
| Text is black or white, whichever contrasts more (at least about 4.58:1) | `CORE/Theme/Contrast.swift` |
| 1 pt secondary outline when the fill is under 1.5:1 against the page | `UI/Theme/LessonTileStyle.swift` |
| Past lesson: fill mixed 50 % towards the page; text stays legible | same |
| Accents (progress bars) pushed to at least 3:1 (`contrastSafeAccent`) | same |

### 3.3 SubjectBadge (`UI/Components/SubjectBadge.swift`)

Rounded square, radius = 0.28 × size, default 32 pt (40 in rows). Content: emoji at 0.55 × size, else symbol at 0.5, else short name (bold, 0.38), else first letter. Hidden from screen readers because the name sits next to it.

**Desktop (PROPOSED):** 16 px in sidebar and palette, 20 px in table rows and editor chips, 32 px on Today. Hover shows the full name; right-click opens the subject menu (Edit, Open notes, New task).

## 4. Typography

### 4.1 Mobile scale (`UI/Theme/Typography.swift`; sizes at default text size from the Android `Typography.kt`)

| Role | Style | Size pt | Desktop px (PROPOSED) |
|---|---|---|---|
| Screen title | large title | 34 | 24 semibold |
| Current lesson | title2 semibold | 22 | 20 semibold |
| Row title | headline (semibold) | 17 | 14 semibold |
| Room, teacher, values | body | 17 | 14 |
| Metadata | footnote | 13 | 12 |
| Badges only | caption / caption2 | 12 / 11 | 11 minimum |
| Times, countdowns, period numbers | rounded, tabular digits; countdown semibold | inherits | rounded, `tabular-nums` |
| NOW marker | heavy, uppercase, tracking 0.5 | 12 or 15 | 11 or 13, weight 800 |
| Note body (new) | derived from body | none | 16, line height 1.6; column width in [DESIGN_PROPOSAL §3](DESIGN_PROPOSAL.md#3-layout-preferred-and-alternative) |

Rule carried over: nothing below the metadata size holds real data. (Mobile grid cells are the exception, using caption2.)

**Desktop:** sizes in `rem` so app zoom and the OS text scale work; grid cells may ellipsise but the full text is in tooltip and detail panel.

### 4.2 Fonts (PROPOSED: follow the Android substitution)

Apple's SF fonts are not licensed for use off Apple platforms. Android bundles the files below (`android/design/src/main/res/font/`); licence texts are in `android/design/src/main/assets/licenses/` and were read for this document.

| Use | Font (file) | Version | Licence |
|---|---|---|---|
| UI and notes | Inter variable, `opsz` + `wght` (`inter.ttf`) | 4.001 | SIL OFL 1.1 |
| Times and numbers | Open Runde, with digits made equal-width by `android/tools/rounded_font.py` | 1.001 | SIL OFL 1.1 |
| Code blocks | JetBrains Mono regular, semibold | 2.304 | SIL OFL 1.1 |

OFL fonts may be bundled with an AGPL application; ship each licence text and list it under Acknowledgments. Android also tracks Inter to match SF widths (about −0.028 em at 17 pt, −0.020 at 13 pt); on desktop start with no tracking and tune by eye. Scripts not covered by these files (Japanese, Simplified Chinese) need a system font fallback.

## 5. Spacing, shape, elevation

| Item | Mobile value | Source | Desktop (PROPOSED) |
|---|---|---|---|
| Spacing steps | 8, 12, 6, 4, 2 most used; then 10, 16. No formal scale | `UI/`, `App/Sources/` | 2 4 6 8 12 16 24 |
| Screen side padding | 16 | views | 24; text column width in [DESIGN_PROPOSAL §3](DESIGN_PROPOSAL.md#3-layout-preferred-and-alternative) |
| Lesson tile | padding 14 (×1.25 large), radius 18 | `App/Sources/Timetable/Shared/LessonTileView.swift` | padding 12, radius 12 |
| Card | radius 16, continuous | `DesignTokens+SwiftUI.swift` | 12 (CSS has plain circular corners) |
| Grid cell | radius 8, gap 4 | `App/Sources/Timetable/DayPeriodGridView.swift` | keep |
| Today's column highlight | radius 10, ink 12 % | same | keep |
| Chips, badges | capsule | views | keep |
| Hit target | 44 pt | file headers | 32 px controls; never under 24 × 24 |
| Shadow | none (one exception: import progress, black 12 %, radius 12, y 4) | `ImportProcessingView` | floating layers only, same value |

System cards in screenshots look rounder than 16 (about 24 pt, ESTIMATED).

**Window adaptation (PROPOSED).** Breakpoints, minimum window and panel widths are defined once, in [DESIGN_PROPOSAL §3](DESIGN_PROPOSAL.md#3-layout-preferred-and-alternative). Mobile starting point: `docs/specs/ADAPTIVE_LAYOUT.md`.

Density: mobile has comfortable / compact. Desktop keeps both; compact = 28 px rows, comfortable = 36 px.

## 6. Icons

Mobile rule: one symbol per concept (`UI/Theme/AppSymbol.swift`), using SF Symbols, which cannot ship off Apple platforms.

**PROPOSED:** reuse the Android set, exported as SVG, and add only from Lucide.

| Fact (checked) | Source |
|---|---|
| 184 symbols: 66 built from Lucide 1.96.0 paths, 118 drawn by hand for Tabula; none from SF or Material Symbols files | `android/design/README.md`, `android/tools/icons.py` |
| Lucide: ISC; a listed subset derived from Feather is MIT | `android/design/src/main/assets/licenses/Lucide.txt` |

Both are permissive and compatible with AGPL distribution; ship both notices. The hand-drawn shapes need the owner's confirmation that they are contributed under this repository's licence.

Concept map (SF names used as ids): room map pin · building · teacher person · type tag · notes · bring backpack · time clock · change clock-with-badge · cancelled x-circle · extra plus-circle · task checklist · exam graduation cap · grade bar chart · overdue warning triangle · date calendar · repeat · attachment paperclip · priority double/triple exclamation · done filled check circle · countdown hourglass · holiday beach umbrella · absence person-with-x · reminder bell · today sun · settings gear · Pro lock.

Desktop: 16 px in menus and rows, 20 px in the toolbar; every icon-only button has a tooltip with its name and shortcut, and an accessible name.

## 7. Components

Each row: what mobile does, then the PROPOSED desktop form.

| Component | Mobile evidence | Window and density | Mouse | Keyboard |
|---|---|---|---|---|
| NOW marker: yellow slanted hand-swipe shape with black word | `UI/Components/NowMarker.swift` | Same size at any width | Tooltip with end time | Not focusable; announced as text |
| Current-lesson ring: 4.5 pt black with 3 pt yellow inset | `App/Sources/Timetable/Shared/TimetableMarkers.swift` | Keep widths | Unaffected by hover | Focus ring sits outside it |
| Today hero: NOW + "until", title, room, teacher, ink progress, "25 min left", "Next" line | `App/Sources/Today/TodayHeroView.swift`, screenshots ESTIMATED | Left column; due list moves beside it in wide windows | Click opens lesson panel; right-click: Add homework, Open note | Open; add homework |
| Lesson tile: full subject fill, name, period number capsule, time, room, status and work badges | `LessonTileView.swift` | Wide: 2 tiles per row | Hover reveals `…`; right-click same menu as grid cell | Arrows move; open |
| Lesson row: badge + title, time, fields; cancelled 0.6 opacity + strikethrough | `LessonRowView` | Extra columns (room, teacher) when wide | Row hover tint; right-click menu | Arrows move; open |
| Grid, days as rows × periods as columns (default; setting swaps) | `DayPeriodGridView.swift` | Whole week visible with room and teacher; the grid is a data table and may scroll sideways through periods when columns fall under the minimum; the list form replaces it below 600 CSS px, when fewer than three period columns fit, or by the student's choice ([DESIGN_PROPOSAL §3](DESIGN_PROPOSAL.md#3-layout-preferred-and-alternative), §4) | Hover tooltip with full detail; click free cell = quick add; double-click or Enter on a lesson = open its notes (editing is in the inspector and context menu); drag not assumed | Arrows move between cells; open, add, context menu |
| Cell badge, one slot, bottom-trailing: cancelled > absent > exam > tasks > change | `LessonCellBadge`, `UI/Components/TimetableCellPresentation.swift` | With space, show all | Tooltip names it; legend in a popover | In the cell's accessible name |
| Week / Day: hour 72 pt (compact 54), min block 24, hairlines 0.5, now-line 2 pt correction on 4 pt backplate with time capsule | `App/Sources/Timetable/TimeBlockViews.swift` | Hour height follows window height, 48–72 px | Click block opens panel | Previous / next week, jump to today |
| Free slot: secondary 10 % fill; pressed: dashed outline + plus | grid views | Same | The dashed plus appears on hover | Same on focus |
| Task row: round checkbox, title, subject badge + name, meta (subtasks 2/5, repeat, "In 2 days") | `App/Sources/Tasks/TasksRootView.swift`, screenshots ESTIMATED | One-line row in compact density; detail panel on the right | Click checkbox completes; row opens panel; hover shows due and delete actions | Complete, open, delete with undo |
| Task groups: Overdue (correction + triangle), Today, Tomorrow, This week, Later, No date, with counts | `UI/Tasks/TaskListModel.swift` | Same order | Collapse by header click | Header is a toggle button |
| Undo toast | tasks views | Bottom centre of content, not of the screen | Stays while hovered | Undo command does the same |
| Cards and grouped lists, header label above | settings, editors | Capped readable column, centred | — | Tab order follows reading order |
| Exam "next" card, outlined, "in 9 days" | `App/Sources/Exams/ExamsRootView.swift` | Card beside the list when wide | Click opens panel | Open |
| Editor sheet: Cancel / Save, Save disabled until valid, errors after first edit, discard confirmation | `App/Sources/Editors/EditorSupport.swift` | Side panel or dialog, not a full sheet | Click outside keeps a dirty form | Cancel (confirms if dirty), save |
| Choice card (onboarding): icon + radio, selected 2 pt ink border | screenshots ESTIMATED | 2 × 2 grid | Whole card clickable | Radio group with arrows |
| Palette swatches + live tile preview | `App/Sources/Editors/SubjectEditor.swift` | Preview beside swatches | Click | Arrows; colour name announced |
| Empty state: what this is + one action | holiday and no-lesson states | Centred in the content column | — | Action gets initial focus |

## 8. Interaction states

| State | Mobile evidence | Desktop (PROPOSED) |
|---|---|---|
| Hover | none | Neutral overlay: secondary 10 % (the free-slot fill). On subject fills: 2 px inset of the tile's text colour at 40 % |
| Focus | none | 2 px ink outline, 2 px offset, so it reads on the page colour even around a dark subject fill; `:focus-visible` |
| Pressed | dashed outline on free slot | Overlay at 16 % |
| Selected | 2 pt ink border (choice card); ink 12 % (today column) | Rows and cells: ink 12 % fill. Secondary text on a selection switches to primary text: pencil there falls to 3.87:1 (light page) and 4.38:1 (dark nested card). Correction text is also under 4.5 on some selections (4.16 light page, 3.99 dark nested), so keep the label primary with a red icon |
| Disabled | grey fill, pencil label (`onInkLabel`) | Same, `aria-disabled`, tooltip says why |
| Done | ink filled check + strikethrough | Same |
| Cancelled | strikethrough + reduced opacity (0.4 grid, 0.6 row) + symbol | No opacity. Fill mixed 50 % towards the page (the past-fill rule), text in black or white at full strength, strikethrough and symbol. Computed over all four palettes: at least 6.13:1 light, 4.59:1 dark |
| Past | fill mixed 50 % to page | Same |

### 8.1 Motion

| Mobile | Desktop (PROPOSED) |
|---|---|
| Launch mark swipe 0.3 s ease-out; smooth transitions in import; default undo-toast slide. All respect Reduce Motion. A pen-stroke completion check is specified (`docs/ux-review/design_ui_ux_fix_OPUS.md` §9) but no implementation was found | Under 200 ms, opacity or small slide; none under `prefers-reduced-motion`. The now-line never animates |

### 8.2 Screen states (PROPOSED)

| State | Light | Dark |
|---|---|---|
| Loading | Skeleton blocks #F2F2F7 on card #FFFFFF, shown after 300 ms; no shimmer under reduced motion | Skeleton blocks #2C2C2E on card #1C1C1E |
| Empty | Centred on page #F2F2F7: icon and sentence in #6C6C70, one ink #2541B2 button with white text | Page #000000, #A1A1A6, ink #8EA2FF button with black text |
| Error | Card #FFFFFF where the content would be: correction #C62828 warning icon, black message, "Retry" in ink | Card #1C1C1E: #FF6961 icon, white message, "Retry" in #8EA2FF |
| Offline | Slim bar in nested #F2F2F7 on card: cloud-off icon and text in #6C6C70, content stays usable | Bar #2C2C2E, icon and text #A1A1A6 |

### 8.3 Keyboard

Shortcuts are defined in one table: [SHORTCUTS](specs/SHORTCUTS.md).

## 9. Proposed desktop tokens

**Everything in this table is PROPOSED.** Values reuse or derive from section 2 and 5; the last column says how.

| CSS custom property | Light | Dark | Derived from |
|---|---|---|---|
| `--tb-ink` | #2541B2 | #8EA2FF | ink |
| `--tb-on-ink` | #FFFFFF | #000000 | onInk |
| `--tb-correction` | #C62828 | #FF6961 | correction |
| `--tb-on-correction` | #FFFFFF | #000000 | onCorrection |
| `--tb-changed` | #B35C00 | #FFB340 | changed; card surfaces only (4.23:1 on the light page) |
| `--tb-highlighter` | #FFE04A | #FFE04A | highlighter |
| `--tb-on-highlighter` | #000000 | #000000 | onHighlighter |
| `--tb-text` | #000000 | #FFFFFF | system label |
| `--tb-text-data` | #6C6C70 | #A1A1A6 | pencil |
| `--tb-text-label` | rgba(60,60,67,.6) | rgba(235,235,245,.6) | secondary label; decorative labels only |
| `--tb-page` | #F2F2F7 | #000000 | page |
| `--tb-card` | #FFFFFF | #1C1C1E | card |
| `--tb-nested` | #F2F2F7 | #2C2C2E | nested card |
| `--tb-sidebar-bg` | #F2F2F7 | #000000 | page |
| `--tb-toolbar-bg` | #F2F2F7 | #000000 | page |
| `--tb-editor-bg` | #FFFFFF | #1C1C1E | card (writing paper) |
| `--tb-table-header-bg` | #F2F2F7 | #2C2C2E | nested card |
| `--tb-table-border` | rgba(60,60,67,.18) | rgba(235,235,245,.18) | grid hairline (secondary at 30 %, so .6 × .3) |
| `--tb-cell-border-active` | 2px #2541B2 | 2px #8EA2FF | ink; border of the active or selected table cell: 8.48 / 7.10 on card, 7.60 / 5.82 on header |
| `--tb-hover` | rgba(60,60,67,.06) | rgba(235,235,245,.06) | free-slot fill (secondary 10 % of a .6 label) |
| `--tb-pressed` | rgba(60,60,67,.10) | rgba(235,235,245,.10) | same, 16 % |
| `--tb-selection` | rgba(37,65,178,.12) | rgba(142,162,255,.12) | today-column ink 12 % |
| `--tb-text-selection` | rgba(37,65,178,.22) | rgba(142,162,255,.30) | ink, stronger for caret text |
| `--tb-focus-ring` | #2541B2 | #8EA2FF | ink, as the selected-card border |
| `--tb-focus-width` / `--tb-focus-offset` | 2px / 2px | same | selected-card border |
| `--tb-radius-cell` / `-control` / `-card` | 8px / 8px / 12px | same | grid cell, card |
| `--tb-space-1…7` | 2 4 6 8 12 16 24 px | same | spacing in use |
| `--tb-row-height` | 28px compact, 36px comfortable | same | density setting |
| `--tb-content-width` | 720px max | same | mobile readable column 672; [DESIGN_PROPOSAL §3](DESIGN_PROPOSAL.md#3-layout-preferred-and-alternative) |
| `--tb-sidebar-width` | 240px | same | [DESIGN_PROPOSAL §3](DESIGN_PROPOSAL.md#3-layout-preferred-and-alternative) |
| `--tb-font-ui` / `-rounded` / `-mono` | Inter / Open Runde (equal-width digits) / JetBrains Mono | same | section 4.2 |

Computed contrast (WCAG 2.x): ink on card 8.48 / 7.10, on page 7.60 / 8.76; data text on card 5.23 / 6.61, on page 4.69 / 8.16; correction on card 5.62 / 6.03 (light / dark).

## 10. Missing evidence

No screenshot viewed for this document showed:

- any wide, iPad, landscape or two-pane layout (the code has a split view and inspector, but no captures), which is the largest gap for desktop;
- hover, focus or keyboard states (none exist on a phone);
- empty states for tasks, exams, timetable, grades, absences or search;
- error, permission-denied, sync-conflict or locked-feature states;
- exam or cancelled-day emphasis on Today, or overlapping lessons;
- ocean, sunset or pastel packs applied to a real timetable, or very light or dark custom colours;
- dark mode for onboarding, editors or most settings;
- increased contrast and accessibility text sizes (captures exist in the mobile repo but were not reviewed);
- a notes editor, rich tables, command palette, flashcards or sign-in (mobile has none).

Screenshot observations here come from downscaled views, and an older set shows the grid turned (days as columns). The code default is days as rows.

## 11. Carries over / Replaced on desktop

| Carries over | Replaced on desktop |
|---|---|
| Subject colour, symbol, code and auto black/white text; same palettes and ids | Floating tab bar → sidebar |
| One meaning per semantic colour | Modal sheets → side panel or dialog |
| NOW swipe, black-and-yellow ring, red now-line with time | 44 pt targets, full-width pill buttons, large titles → denser rows |
| Rounded tabular numbers | Swipe actions, long press, haptics → context menus, hover actions, shortcuts |
| Grid in either orientation, Week, Day, Tiles | Horizontally scrolling grid with truncated rooms → whole week visible |
| Terms: Today, Timetable, Tasks (Homework, To-do, Assignment), Exams, Lesson, Period, Bell schedule, Week A/B, Absences, Subjects, Terms & holidays | Chevron drill-in settings → settings with sections: its own window on macOS (app menu, Cmd+,), a route on Windows |
| No decorative motion; symbol and text, never colour alone | SF fonts and SF Symbols → Inter, Open Runde, Android icon set |
| Contrast rules, strikethrough for cancelled, Reduce Motion | Widgets, Live Activity, watch, camera scan → not carried; tray icon (on by default, can be switched off), file and paste import |
