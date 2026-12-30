# Tabula Desktop design language: the mobile identity and what carries over

**Status: evidence.** This document records what the Tabula mobile apps do and says, pattern by pattern, what the approved desktop look (owner, 2026-12-30) takes over, changes or drops. **It defines no desktop value.** Colours, sizes, type, states and components of the desktop are in [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md); screens in [DESIGN_PROPOSAL.md](DESIGN_PROPOSAL.md).

## How to read it

| Label | Meaning |
|---|---|
| (unlabelled value) | Read from mobile source code or a bundled file; path given |
| ESTIMATED | Judged from a screenshot; not measured |
| "Desktop" columns | How the approved look treats the pattern, in words; the value is in DESIGN_SYSTEM |

Paths are relative to the mobile repository (`tabula-app-ios`). `UI/` = `Packages/TimetableUI/Sources/TimetableUI/`, `CORE/` = `Packages/TimetableCore/Sources/TimetableCore/`. Files under `android/` are on its `android-port` branch.

## 1. Character

The identity is called "Exercise book" (`UI/Theme/DesignTokens.swift`): royal-blue ink, a red correcting pen, one yellow highlighter, on plain paper surfaces.

| Trait | Evidence | Desktop |
|---|---|---|
| Calm surfaces; depth by surface tier, no shadows or gradients | `UI/Theme/DesignTokens+SwiftUI.swift` | **Changed.** Depth comes from glass over a soft backdrop, soft shadows and nearly opaque paper. The calm stays: one neutral shell, no gradient on content |
| Present moment first, then what is due, then the rest | Today screen, `App/Sources/Today/TodayRootView.swift` | Kept |
| One hand-drawn signature element (NOW) | `UI/Components/NowMarker.swift` | Kept, with the same shape. The exercise book also became the backdrop: large sheets of squared and ruled paper behind the glass, and floating pages behind the sign-in card |
| Plain sentences and relative time ("in 9 days") | Screenshots, ESTIMATED | Kept; full date in a tooltip |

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

**Desktop.** The *meanings* carry over one to one. The *values* were tuned for glass, because mobile's were tested on flat surfaces only:

| Meaning | Carries over as | What changed and why |
|---|---|---|
| ink | `ink` for words, outlines and focus; a separate, brighter `btn` for fills | light ink is the same blue; dark ink is lighter; text on a filled button is white in both themes (black on mobile's dark) |
| correction | `red` | darker in light, softer in dark, to stay legible on tinted glass |
| changed | `changed` | darker in light; mobile's value was too weak outside cards |
| highlighter | `hl` | unchanged, and still only the present moment |
| pencil | `pencil` | darker in light, lighter in dark |

Hover never uses a colour with a meaning.

### 2.2 Surfaces

| Tier | Light | Dark | Evidence |
|---|---|---|---|
| page | #F2F2F7 | #000000 | iOS system grouped background; `DesignTokens.swift` reference values |
| card | #FFFFFF | #1C1C1E | same |
| nested card | #F2F2F7 | #2C2C2E | same |
| secondary label | rgba(60,60,67,.6) | rgba(235,235,245,.6) | same; only 3.44:1 on white, so not for data |

Never grey cards on white. `correction` and `pencil` are tested only on these surfaces, not on grey system fills.

**Desktop.** The three flat tiers are replaced by window glass, panel glass, floating glass, paper, card and nested ([DESIGN_SYSTEM §2.3](DESIGN_SYSTEM.md#23-glass-and-paper-surfaces)). The rule behind them stays: a tier says what a thing is. In the solid variant the desktop looks closest to mobile. Dark is a deep blue-grey, not black.

### 2.3 Light and dark

| Behaviour | Evidence | Desktop |
|---|---|---|
| Follows the system; no in-app appearance switch | `App/Sources/Settings/SettingsColoursView.swift` | Follow the system by default; add System / Light / Dark (the data model already has auto/light/dark) |
| Subject fills identical in both | `CORE/Theme/PalettePack.swift`, screenshots | Same |
| Dark ink is light, so text on it is black | `onInk` | Changed: white on a deeper blue fill |
| Increased-contrast variants for every token | `DesignTokens.swift` | Follow `prefers-contrast: more` |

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

**Desktop.** Kept: the same rounded square with the emoji, in more sizes, always beside the name. New: the subject's colour also becomes the **frame of a page's card**, the pale fill and left edge of a **timetable tile**, and a mark in the month ([DESIGN_SYSTEM §4](DESIGN_SYSTEM.md#4-subject-identity)). The rule of §3.2 for black or white text holds on every full fill; pale tiles mix a dark or light text colour from the subject.

## 4. Typography

### 4.1 Mobile scale (`UI/Theme/Typography.swift`; sizes at default text size from the Android `Typography.kt`)

| Role | Style | Size pt |
|---|---|---|
| Screen title | large title | 34 |
| Current lesson | title2 semibold | 22 |
| Row title | headline (semibold) | 17 |
| Room, teacher, values | body | 17 |
| Metadata | footnote | 13 |
| Badges only | caption / caption2 | 12 / 11 |
| Times, countdowns, period numbers | rounded, tabular digits; countdown semibold | inherits |
| NOW marker | heavy, uppercase, tracking 0.5 | 12 or 15 |

Rule carried over: nothing below the metadata size holds real data; on both platforms the small text of a timetable cell and of key caps is the exception.

**Desktop.** Large titles carry over almost at mobile size; rows are denser. Numbers stay tabular but are set in Inter, as in the approved screens, not in the rounded font. Scale: [DESIGN_SYSTEM §3.3](DESIGN_SYSTEM.md#33-type).

### 4.2 Fonts

Apple's SF fonts are not licensed for use off Apple platforms. Android bundles the files below (`android/design/src/main/res/font/`); licence texts are in `android/design/src/main/assets/licenses/` and were read for this document.

| Use | Font (file) | Version | Licence |
|---|---|---|---|
| UI and notes | Inter variable, `opsz` + `wght` (`inter.ttf`) | 4.001 | SIL OFL 1.1 |
| Times and numbers, **Android only**; the desktop uses Inter with tabular figures | Open Runde, with digits made equal-width by `android/tools/rounded_font.py` | 1.001 | SIL OFL 1.1 |
| Code blocks | JetBrains Mono regular, semibold | 2.304 | SIL OFL 1.1 |

OFL fonts may be bundled with an AGPL application; ship each licence text and list it under Acknowledgments. Android also tracks Inter to match SF widths (about −0.028 em at 17 pt, −0.020 at 13 pt); the desktop tightens titles only. Scripts not covered by these files (Japanese, Simplified Chinese) need a system font fallback.

## 5. Spacing, shape, elevation

| Item | Mobile value | Source | Desktop |
|---|---|---|---|
| Spacing steps | 8, 12, 6, 4, 2 most used; then 10, 16. No formal scale | `UI/`, `App/Sources/` | a named scale |
| Screen side padding | 16 | views | wider |
| Lesson tile | padding 14 (×1.25 large), radius 18 | `App/Sources/Timetable/Shared/LessonTileView.swift` | smaller radius in the grid |
| Card | radius 16, continuous | `DesignTokens+SwiftUI.swift` | slightly rounder, because CSS corners are plain circles |
| Grid cell | radius 8, gap 4 | `App/Sources/Timetable/DayPeriodGridView.swift` | same gap, rounder |
| Today's column highlight | radius 10, ink 12 % | same | kept, on the day's label |
| Chips, badges | capsule | views | kept; buttons are capsules too |
| Hit target | 44 pt | file headers | smaller controls for a mouse, never under 24 × 24 |
| Shadow | none (one exception: import progress, black 12 %, radius 12, y 4) | `ImportProcessingView` | soft shadows on every raised surface |

Values: [DESIGN_SYSTEM §3](DESIGN_SYSTEM.md#3-shape-space-type-elevation).

System cards in screenshots look rounder than 16 (about 24 pt, ESTIMATED).

Window sizes, breakpoints and panel widths are defined once, in [DESIGN_SYSTEM §6.2](DESIGN_SYSTEM.md#62-the-size-table). Mobile starting point: `docs/specs/ADAPTIVE_LAYOUT.md`. Mobile's comfortable and compact densities carry over to the sidebar and the lists.

## 6. Icons

Mobile rule: one symbol per concept (`UI/Theme/AppSymbol.swift`), using SF Symbols, which cannot ship off Apple platforms.

**Desktop:** Lucide shapes in one stroke, as drawn in the approved screens, plus the Android set exported as SVG for what Lucide lacks.

| Fact (checked) | Source |
|---|---|
| 184 symbols: 66 built from Lucide 1.96.0 paths, 118 drawn by hand for Tabula; none from SF or Material Symbols files | `android/design/README.md`, `android/tools/icons.py` |
| Lucide: ISC; a listed subset derived from Feather is MIT | `android/design/src/main/assets/licenses/Lucide.txt` |

Both are permissive and compatible with AGPL distribution; ship both notices. The hand-drawn shapes need the owner's confirmation that they are contributed under this repository's licence.

Concept map (SF names used as ids): room map pin · building · teacher person · type tag · notes · bring backpack · time clock · change clock-with-badge · cancelled x-circle · extra plus-circle · task checklist · exam graduation cap · grade bar chart · overdue warning triangle · date calendar · repeat · attachment paperclip · priority double/triple exclamation · done filled check circle · countdown hourglass · holiday beach umbrella · absence person-with-x · reminder bell · today sun · settings gear · Pro lock.

Sizes and stroke: [DESIGN_SYSTEM §8.22](DESIGN_SYSTEM.md#822-icons).

## 7. Components

Each row: what mobile does, then how it behaves with a window, a mouse and a keyboard. Looks and sizes: [DESIGN_SYSTEM §8](DESIGN_SYSTEM.md#8-components).

| Component | Mobile evidence | Window and density | Mouse | Keyboard |
|---|---|---|---|---|
| NOW marker: yellow slanted hand-swipe shape with black word | `UI/Components/NowMarker.swift` | Same size at any width | Tooltip with end time | Not focusable; announced as text |
| Current-lesson ring: 4.5 pt black with 3 pt yellow inset | `App/Sources/Timetable/Shared/TimetableMarkers.swift` | Same idea, thinner | Unaffected by hover | Focus ring sits outside it |
| Today hero: NOW + "until", title, room, teacher, ink progress, "25 min left", "Next" line | `App/Sources/Today/TodayHeroView.swift`, screenshots ESTIMATED | Full width, with the linked page beside it; due list below at the right | Buttons act; right-click: Add homework, Open notes | Open; add homework |
| Lesson tile: full subject fill (desktop: pale by default, full as an option), name, period number capsule, time, room, status and work badges | `LessonTileView.swift` | Wide: 2 tiles per row | Hover reveals `…`; right-click same menu as grid cell | Arrows move; open |
| Lesson row: badge + title, time, fields; cancelled 0.6 opacity + strikethrough | `LessonRowView` | Extra columns (room, teacher) when wide | Row hover tint; right-click menu | Arrows move; open |
| Grid, days as rows × periods as columns (default; setting swaps) | `DayPeriodGridView.swift` | Whole week visible with room and teacher; the grid is a data table and may scroll sideways through periods when columns fall under the minimum; the list form replaces it below 600 CSS px, when fewer than three period columns fit, or by the student's choice ([DESIGN_SYSTEM §6.2](DESIGN_SYSTEM.md#62-the-size-table)) | Hover tooltip with full detail; click free cell = quick add; double-click or Enter on a lesson = open its notes (editing is in the inspector and context menu); drag not assumed | Arrows move between cells; open, add, context menu |
| Cell badge, one slot, bottom-trailing: cancelled > absent > exam > tasks > change | `LessonCellBadge`, `UI/Components/TimetableCellPresentation.swift` | One badge at the top right; the rest in the inspector | Tooltip names it; legend under the grid | In the cell's accessible name |
| Week / Day: hour 72 pt (compact 54), min block 24, hairlines 0.5, now-line 2 pt correction on 4 pt backplate with time capsule | `App/Sources/Timetable/TimeBlockViews.swift` | Hour height follows window height | Click block opens panel | Previous / next week, jump to today |
| Free slot: secondary 10 % fill; pressed: dashed outline + plus | grid views | Same | The dashed plus appears on hover | Same on focus |
| Task row: round checkbox, title, subject badge + name, meta (subtasks 2/5, repeat, "In 2 days") | `App/Sources/Tasks/TasksRootView.swift`, screenshots ESTIMATED | One-line row in compact density; detail panel on the right | Click checkbox completes; row opens panel; hover shows due and delete actions | Complete, open, delete with undo |
| Task groups: Overdue (correction + triangle), Today, Tomorrow, This week, Later, No date, with counts | `UI/Tasks/TaskListModel.swift` | Same order; a board shows the same groups as columns | Collapse by header click | Header is a toggle button |
| Undo toast | tasks views | Bottom centre of content, not of the screen | Stays while hovered | Undo command does the same |
| Cards and grouped lists, header label above | settings, editors | Capped readable column, centred | — | Tab order follows reading order |
| Exam "next" card, outlined, "in 9 days" | `App/Sources/Exams/ExamsRootView.swift` | Card beside the list when wide | Click opens panel | Open |
| Editor sheet: Cancel / Save, Save disabled until valid, errors after first edit, discard confirmation | `App/Sources/Editors/EditorSupport.swift` | Side panel or dialog, not a full sheet | Click outside keeps a dirty form | Cancel (confirms if dirty), save |
| Choice card (onboarding): icon + radio, selected 2 pt ink border | screenshots ESTIMATED | 2 × 2 grid | Whole card clickable | Radio group with arrows |
| Palette swatches + live tile preview | `App/Sources/Editors/SubjectEditor.swift` | Preview beside swatches | Click | Arrows; colour name announced |
| Empty state: what this is + one action | holiday and no-lesson states | Centred in the content column | — | Action gets initial focus |

## 8. Interaction states

| State | Mobile evidence | Desktop |
|---|---|---|
| Hover, focus | none | new: neutral overlay; blue outline |
| Pressed | dashed outline on a free slot | overlay; the dashed outline marks a free slot on hover and focus |
| Selected | 2 pt ink border (choice card); ink 12 % (today column) | neutral fill in lists, ink outline on tiles and cards. Changed: ink-tinted rows were too weak for red and grey text |
| Disabled | grey fill, pencil label (`onInkLabel`) | same, with the reason in a tooltip |
| Done | ink filled check + strikethrough | same |
| Cancelled | strikethrough + reduced opacity (0.4 grid, 0.6 row) + symbol | strikethrough, symbol and dashed outline on a pale fill; text is not faded |
| Past | fill mixed 50 % to page | same in full colour; paler still in soft colour |
| Motion | launch mark swipe 0.3 s ease-out; smooth transitions in import; default undo-toast slide. All respect Reduce Motion. A pen-stroke completion check is specified (`docs/ux-review/design_ui_ux_fix_OPUS.md` §9) but no implementation was found | short fades and slides only; the now-line never animates |

Values, and the loading, empty, error and offline states: [DESIGN_SYSTEM §7](DESIGN_SYSTEM.md#7-states-common-to-all-components). Keys: [SHORTCUTS](specs/SHORTCUTS.md).

## 9. The former desktop token table

An earlier version of this section proposed desktop tokens (`--tb-…`) derived from the flat mobile surfaces. The approved look replaces them; they must not be used. The tokens are in [DESIGN_SYSTEM §2](DESIGN_SYSTEM.md#2-colour-tokens).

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

Wide layout, hover, the editor and sign-in are now answered by the approved desktop screens, not by mobile evidence.

Screenshot observations here come from downscaled views, and an older set shows the grid turned (days as columns). The code default is days as rows.

## 11. Carries over / Replaced on desktop

| Carries over | Replaced on desktop |
|---|---|
| Subject colour, symbol, code and auto black/white text; same palettes and ids | Floating tab bar → sidebar; flat surfaces → glass and paper |
| One meaning per semantic colour | Modal sheets → inspector |
| NOW swipe, black-and-yellow ring, red now-line with time | 44 pt targets, full-width buttons → denser rows and small pill buttons; large titles stay |
| Tabular numbers | Rounded digits → Inter. Swipe actions, long press, haptics → context menus, hover actions, shortcuts |
| Grid in either orientation, Week, Day, Tiles | Horizontally scrolling grid with truncated rooms → whole week visible |
| Terms: Today, Timetable, Tasks (Homework, To-do, Assignment), Exams, Lesson, Period, Bell schedule, Week A/B, Absences, Subjects, Terms & holidays | Chevron drill-in settings → settings with sections: its own window on macOS (app menu, Cmd+,), a route on Windows |
| No decorative motion; symbol and text, never colour alone | SF fonts and SF Symbols → Inter, Lucide and the Android icon set |
| Contrast rules, strikethrough for cancelled, Reduce Motion | Live Activity → lesson countdown in the window. Widgets, watch, camera scan → not carried; tray icon (on by default, can be switched off), file and paste import |
