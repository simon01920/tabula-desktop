# Desktop navigation and design proposal (P1)

Status: **PROPOSED**. Nothing here is implemented or visually approved. The visual checkpoint (brief §4) decides the final look; this document decides how a student moves through the product. Evidence for the mobile identity is in [DESIGN_LANGUAGE.md](DESIGN_LANGUAGE.md); rationale is in [UX_PRINCIPLES.md](UX_PRINCIPLES.md); the approved result will be recorded in [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md). Keyboard shortcuts are assigned in one place only: [specs/SHORTCUTS.md](specs/SHORTCUTS.md).

Evidence used: the mobile source and screenshots (four viewed at full resolution by the lead, about 45 more by a subagent as contact sheets), the two owner references **as described in the brief** (the image files were not found on this machine, so they were not inspected), and free public research. No capture service was used.

## 1. One rule for translating mobile to desktop

| Mobile | Desktop |
|---|---|
| Tab (Today, Timetable, Tasks, Exams, Settings) | Sidebar item |
| Pushed screen | Page with a breadcrumb and back/forward history |
| Sheet (lesson detail, task detail, exam detail) | **Inspector**: a panel on the right, or an overlay when the window is narrow |
| Swipe action | Context menu and a keyboard shortcut |
| Full-width pill button | Normal button in the page header (one primary action per page) |
| Widgets, Live Activity | Tray "Now and Next" |
| Siri / Control Centre "Add homework" | Global quick-add hotkey and tray item |

Everything else carries over unchanged: subject colour with emoji and short code, the yellow NOW highlighter used for the present moment only, red for overdue and cancelled, ink blue for actions, rounded tabular digits for times, plain sentences, and the app's own words (Today, Timetable, Tasks, Exams, Lesson, Period, Week A).

## 2. Navigation map

```
Sidebar (240)                         Page                                  Inspector (optional, 320)
────────────────────────────────────  ────────────────────────────────────  ─────────────────────
[Lyceum Dúbrava – 2.B · 2026/27 ▾] ●   ◂ ▸  Subjects › Biológia › Bunka        Lesson · Tue 13 Oct, 3rd
[ Search or jump to…   Ctrl K ] [＋]                          [primary] ⋯ ▣   Tasks from this page (2)
                                                                             Exams linked (1)
PLANNER                                                                      Flashcards (14) · Review
  Today                                                                      Backlinks (3)
  Timetable                                                                  Outline
  Tasks                    3
  Exams
  Review                  12
FAVOURITES            (hidden when empty)
SUBJECTS
  ▸ 🧬 Biológia
  ▸ ➗ Matematika
  ▸ 📖 Slovenský jazyk …
NOTES
  Daily notes
  All pages
────────────────────
  Settings
```

Ten fixed rows, so that the subjects, which the brief puts first, keep most of the height even in a 640 px window.

- **Workspace switcher (top).** Shows the active timetable and school year, and a small sync dot. It switches timetable and lists **earlier years (the archive)**. Mobile already supports several timetables; this is where they live.
- **Planner group.** Today, Timetable, Tasks, Exams (Grades is a view inside Exams, as on mobile), Review (flashcards due). Absences appears here only when absence tracking is switched on, which matches the mobile setting.
- **Subjects group.** The subjects of the active timetable, in the order the student set on mobile. Each expands to its pages. Hover or focus shows "＋" to add a page.
- **Notes group.** Daily notes and All pages. Templates and Recently deleted are filters inside All pages.
- **Settings.** Holds the account ("Sign in" until the student chooses to). Nothing in the sidebar depends on an account. On macOS, Settings also opens from the app menu as its own window; on Windows it is a page.

Routes: `today`, `timetable/{view}/{week}`, `tasks`, `exams`, `exams/grades`, `review`, `absences`, `subject/{id}/{overview|notes|tasks|exams|lessons|grades}`, `page/{id}`, `daily/{date}`, `search?q=`, `archive/{timetableId}`, `settings/{section}`. Every route is restorable: reopening the app returns to the last route with the scroll position and cursor.

## 3. Layout: preferred and alternative

**Preferred (A): sidebar + page + collapsible inspector.**

- The inspector replaces every mobile sheet, so one component covers lesson detail, task detail, exam detail and note context.
- It is docked only on wide windows; otherwise it opens as an overlay over the right edge and closes with Esc. On narrower windows the sidebar becomes an overlay too.
- The editor text column is capped and centred; a per-page switch offers full width for wide tables.
- Why: the acceptance walkthrough needs a note, its lesson and its tasks visible together without leaving the page. On a narrow laptop the same panel degrades to an overlay, so no second design is needed.

**Alternative (B): sidebar + page only.** Details open as a centred dialog; a note shows its lesson and tasks as a strip under the title. Fewer states and best on small screens, but the timetable loses "select a lesson and read it beside the grid", and the note loses side-by-side context. Layout A at narrow width is effectively B, so B is the fallback if the inspector tests badly at the visual checkpoint.

**Rejected as default (C): three permanent columns** (sidebar, list, detail). It suits mail-style lists, but it squeezes the two things that need width here: the weekly grid and the writing surface.

**Build order follows from this:** the page and sidebar first (M0), the inspector as one shared component with two presentations (M0 for lesson detail, reused in M1 and M2).

### The one size table (all values are ESTIMATES to tune on the real grid)

| Window width, CSS px | Sidebar | Inspector | Timetable | Lists and editor |
|---|---|---|---|---|
| ≥ 1180 | docked, 240 | docked, 320, optional | whole week; room and teacher visible | text column up to 720 |
| 860 – 1179 | docked | overlay | whole week, compact density | same |
| 600 – 859 | overlay | overlay | whole week compact; periods scroll sideways when columns fall under the minimum (see the rule below) | full width |
| below 600 | overlay | full-width overlay | the list form of the timetable that mobile already has | single column, mobile order |
| **minimum window 480 × 360** | | | | |

Why the minimum is this low: a 1366 × 768 laptop at 150 % scaling offers about 911 × 512 CSS px, and at 200 % about 683 × 384. App zoom of 200 % in a 1024 px window leaves 512 px. At every width, everything except the timetable grid reflows with no sideways scrolling, and becomes one column below 600 px (WCAG 1.4.10).

**One rule for the timetable grid.** The grid is a data table, which WCAG 1.4.10 exempts from reflow, so it may scroll sideways through periods when columns fall under the minimum. The list form replaces the grid in exactly three cases: the window is narrower than 600 px; fewer than three period columns would fit (the mobile threshold); or the student chooses the list in the view switch.

"Narrow laptop" for the acceptance demonstration: 1024 × 640 and 800 × 600 CSS px.

## 4. Key states

### Today
```
Today                                      Tue 13 Oct · Week B          [Open today's note]
┌───────────────────────────────┐  Due today
│ [NOW] until 10:45             │  ○ Nemčina – Lektion 3      💬 Nemecký jazyk   2/5
│ Slovenský jazyk a literatúra  │  ⚠ 1 overdue task  ›
│ 214 · Mgr. Kováčová           │
│ ▓▓▓▓▓▓░░░░░░  25 min left     │  Next exam
│ Next 10:55 · Biológia · 214   │  Test – organická chémia · in 9 days
│ [Open notes]  [Add homework]  │
└───────────────────────────────┘
Rest of today
10:55  🧬 Biológia        214
11:50  💬 Nemecký jazyk   JAZ-1
```
- The hero card keeps the five mobile states: before school, in lesson, break or free period, after school, day off or holiday.
- **Open notes** (the default action, Enter) is the start of the acceptance walkthrough and it **resumes**, it does not create:
  - if a page is linked to this lesson, it opens there at the last cursor position;
  - otherwise it opens the subject's most recently edited page, with a one-line bar: "Tue 13 Oct, 3rd period · **Link this page to today's lesson** · **New page**";
  - if the subject has no page yet, it offers **New page**, pre-titled, with the cursor in the body.
  Nothing is written until the student types or chooses. Templates are applied only when chosen.
- Wide windows use two columns; narrow windows stack them in the mobile order (now, due, rest of day).
- Busy day: the due list shows five items and "Show all"; overdue stays one row, as on mobile.

### Timetable
- Views as on mobile: Grid (days as rows and periods as columns by default, the other orientation is a setting), Week (time blocks), Day, Tiles, and the List form (chosen in the view switch, or used automatically by the rule in §3). Header: week back/forward, "Week B", view switch, density.
- The desktop grid shows the whole week and has room for teacher as well as room.
- Click selects a lesson and fills the inspector (fields, changes on this day, tasks for this occurrence, "Open notes", "Add homework", "Mark absent", "Change for this day"). Double-click or Enter opens the notes. Arrow keys move between cells. Right-click offers the same actions. A free cell offers quick add.
- Current lesson: yellow and black ring plus the highlighted period header. Cancelled: struck through with a symbol and a muted fill, never colour alone and never low-contrast text.
- One corner badge per cell, in the mobile priority: cancelled, absent, exam, tasks, change. The rest is in the inspector.

**Busy week** (six school days, ten or more periods, double lessons, overlapping lessons, several badges, a changed day) at 1024 × 640:
- The page is about 780 px wide after the sidebar, so ten period columns get about 70 px each. A cell needs about 64 × 44 px to hold emoji and short code.
- What is dropped first as columns narrow: teacher, then room, then the emoji. The three-letter code and the colour always stay.
- Below about 64 px per column the periods scroll sideways; the day labels stay fixed and the current period is scrolled into view.
- A lesson across two periods is one wide cell. Overlapping lessons share the cell in two lanes; a third shows as "+1" and opens in the inspector.
- A changed day carries the "changed" symbol on its day label; each changed lesson keeps its own badge.
- The list form replaces the grid only by the one rule in §3 (narrower than 600 px, fewer than three period columns fit, or by choice).

### Subject overview
```
🧬 Biológia         Mgr. Horváth · 214 · next lesson Thu 10:55                    [New page]
[ Overview ] [ Notes ] [ Tasks ] [ Exams ] [ Lessons ] [ Grades ]

Continue      Bunka – mitóza                            edited yesterday
Next lesson   Thu 15 Oct, 4th period                    [Prepare notes]
Open tasks    ○ Pracovný list – bunka                   due Thu (next lesson)
Next exam     Test – bunka                              in 14 days · 3 of 5 topics
Recent pages  Bunka – mitóza · 13 Oct      Fotosyntéza · 8 Oct      Úvod · 2 Sep
```
- **Notes** view: a plain list (title, lesson date, last edited). When a subject has two or more lesson types (typical at university: Lecture, Seminar, Lab), filter chips **All / Lecture / Seminar / Lab** appear, taken from the lesson types mobile already has; a secondary-school subject with one type shows no chips. This is the direct answer to the Notion reference: retrieve a class page by subject and lesson type without building a database. A card layout (Craft reference) is a later option, not part of v1.
- **Lessons** view: dated occurrences, each with its pages, absence mark and catch-up state.
- If the subject continues one from an earlier year, an "Earlier years" row links to that notebook.

### Editor
```
◂ ▸  Subjects › Biológia › Bunka – mitóza                         Saved · ▣ ⋯
Bunka – mitóza
[Tue 13 Oct · 3rd period · 214]  [+ link lesson]  [Test – bunka]
B I U S  H1 H2 H3  • 1. ☐  ❝ ⌘ ∑  ▦ table  🔗  ✎ homework  ⋯   (contextual table tools appear here)
────────────────────────────────────────────────────────────
⋮⋮ Mitóza má štyri fázy …
```
- The formatting toolbar is **always visible** under the title (Word habit; required by the brief). The slash menu and Markdown shortcuts do the same things from the keyboard. Details: [specs/EDITOR.md](specs/EDITOR.md).
- Lesson and exam links are chips under the title, so a page can belong to several lessons and several exams.
- "Saved" appears only after the local database confirms the write. Offline is shown as a quiet state, never as an error.
- **Focus mode** hides the sidebar, the inspector and the header; the toolbar fades until the pointer moves or a key combination is used. Esc leaves it.

### Homework from a sentence
Two paths, both ending in the same real task:

- **(a) The line is the homework.** With the caret in the line, type `/homework` (the menu opens at the start of a line or after a space). The line becomes a task block and its text becomes the title.
- **(b) A sentence inside a paragraph.** Select it and choose **Make homework** (shortcut, right-click menu or the toolbar button). The sentence stays where it is; a task block is inserted directly below the paragraph with the selection as its title.

In both paths an inline row of editable chips appears first: **Title** · **Subject** (the page's subject) · **Due: next lesson, Thu 15 Oct** · **Type: Homework**. Tab moves between chips, Enter confirms, Esc cancels and changes nothing. After Enter a quiet toast says "Added to Tasks · Undo".

The task block's checkbox is the real task. The same task now shows in Tasks, under the subject's Tasks view, on the lesson in the timetable (badge) and on Today when due. Opening it from any of those places offers "Open source note", which returns to the block. Deleting the block asks nothing and keeps the task ("Task kept in Tasks · Undo").

"Next lesson" follows mobile: it is resolved once to a date and linked to that lesson; it does not move by itself (see [specs/DATA_MODEL.md](specs/DATA_MODEL.md)).

### Tasks
Groups as on mobile: Overdue, Today, Tomorrow, This week, Later, No date, with counts; filter by subject and type; sort by due date or priority. A row at the top adds a task. Selecting a task opens the inspector (subtasks, repeat, reminder, attachments, source note). Completing shows an Undo toast.

### Exams
Upcoming and History; the next exam is the emphasised card with its countdown. The inspector shows fields, the **topic checklist** (per-topic done state is new on desktop), revision sessions, linked pages and "Plan revision". Grades stays the first row, as on mobile.

### Absence recovery
A missed lesson (marked from the lesson inspector, as on mobile) shows "Absent" in the subject's Lessons view with **Create catch-up page**. The student chooses it; the page uses the catch-up template linked to that lesson: what was covered, homework set, notes to copy. Its progress (open or done) is shown next to the absence but is stored separately, so attendance records and catch-up progress never overwrite each other.

### Empty workspace (first run)
No account wall. Three choices, mirroring mobile onboarding: **Set up my timetable**, **Import** (calendar file or link, share code, a backup file from the phone), **Just look around** (sample data with a visible banner). Every planner view has an empty state with one sentence and one action (no timetable, no lessons yet, no tasks, all done, no exams, no grades).

### Long subject list
The Subjects group scrolls on its own; Favourites pins the few that matter; the command palette jumps to any subject by typing. Order stays the student's own (parity with mobile reorder). Sorting today's subjects first is a possible later option, not proposed for v1.

### Archived years
The workspace switcher lists earlier timetables with their school year. Opening one shows it in the same shell with a banner ("Archived · 2025/26"). **Its notes stay editable** (a student may tidy old notes); the timetable and its planner data are read-only until restored. Search has an "Include archive" switch. Archiving, replacing or deleting a timetable never deletes notes.

## 5. Finding things

| Need | Tool | Scope |
|---|---|---|
| Jump to a page, subject or view; run a command | Command palette | Whole workspace. Opens with recent items; typing searches titles first, then content |
| Read all results with filters | "See all results" from the palette | Search page: type (notes, tasks, exams), subject, year, archive |
| Find text in the open note | Find in page, with replace | This page only, labelled "Find in page" |

Search is accent-insensitive (typing "ulohy" finds "úlohy") and highlights the match.

## 6. History, favourites, tabs, windows

- **History:** back and forward across all routes.
- **Breadcrumb:** Subjects › Subject › Page (› Subpage). Each part is a link.
- **Favourites:** any page or subject can be pinned; the group is hidden while empty.
- **Tabs: not in v1.** History, favourites and the palette cover returning to a page, and a tab strip would be a third navigation layer above a sidebar and an inspector. Reconsider after M1 with real use.
- **Windows:** one main window in M0–M1. M2 adds "Open in new window" for a note (useful beside a PDF or a browser) and the small quick-add window opened by the global hotkey (tasks only). Each window type gets only the permissions it needs ([specs/SECURITY.md](specs/SECURITY.md)).

## 7. Shortcuts, menus, title bar, tray

- **Shortcuts:** the single table is [specs/SHORTCUTS.md](specs/SHORTCUTS.md). It avoids Ctrl+Alt on Windows (AltGr on Slovak, Czech and German layouts), the VoiceOver modifier on macOS and system shortcuts, and it keeps single-key shortcuts inside focused lists. Collisions are tested per platform ([specs/RELEASE_TEST_MATRIX.md](specs/RELEASE_TEST_MATRIX.md)).
- **Native menus:** macOS gets a full menu bar (App, File, Edit, View, Go, Format, Window, Help). Windows has no menu bar; the same commands live in the "⋯" menu and the palette.
- **Title bar:** native window decorations in M0 (they keep snap layouts, accessibility and resize behaviour for free). Whether the sidebar should extend under the title bar, as both references do, is decided at the visual checkpoint.
- **Tray (one definition):**
  - M0: a **native tray menu and tooltip**. The tooltip names the next lesson. The menu shows the now and next lines, **Open Tabula** and **Quit**.
  - M2: **Add homework…** in the menu. A small "Now and Next" popover with the Today hero card is optional and decided at the visual checkpoint.
  - The tray icon is on by default and can be switched off in Settings.
  - Closing the window keeps the app in the tray only when reminders are enabled, and the first close says so. Quit always quits.

## 8. Sign-in card

One calm, centred card, original to Tabula, in both themes: email field and **Continue** (sends a 6-digit code and a link; no password needed), **Continue with Google**, **Continue with Apple**, a quiet "Use a password instead" link for students who set one, and **Use Tabula without an account**. States: sending, code entry, wrong or expired code with resend, success, offline, cancelled browser sign-in. Full keyboard path, visible focus. The account flows are specified in [specs/SECURITY.md](specs/SECURITY.md). The Craft sign-in card is the layout reference to capture after approval; public text was too thin to describe it reliably.

## 9. Acceptance walkthrough mapped to this design

| Step in the brief | Where it happens |
|---|---|
| Open the current lesson from Today or the timetable | Today hero **Open notes** (Enter), or Enter on the ringed cell in the grid |
| Resume the subject's notes | The page linked to the lesson opens at the last cursor position; without a linked page, the subject's last edited page opens |
| Turn a sentence into homework due next lesson | Select the sentence → **Make homework** → Enter (path b); or `/homework` on its own line (path a) |
| Find the same task in Tasks and under the subject | Tasks › This week; Subject › Tasks; both show "Open source note" |
| Returning to the page restores their place | Back returns to the block; reopening the app restores route, scroll and cursor |
| Predictable with the keyboard | Every step above has a shortcut in the single table; no step needs the mouse |
| Realistic school week, narrow laptop window | Demonstrated with the synthetic secondary-school fixture at 1024 × 640 and 800 × 600 |

## 10. What is deliberately left out

General-purpose databases, kanban boards, chat, comments and collaboration, document covers, promotional panels, a tab strip, and card galleries. They appear in the references but do not serve the school workflows above.

## 11. Open questions for the visual checkpoint

1. Inspector docked by default on wide windows, or opened on demand?
2. Sidebar under the title bar (overlay style) or native title bar on both platforms?
3. The look of the always-visible toolbar: one row with an overflow menu, and how quiet it can be.
4. Subject Notes view: list only, or list and cards?
5. Density of the desktop timetable grid: how much of teacher, room and badges per cell.
6. Tray: menu only, or menu plus the "Now and Next" popover?

Each is answered with the Banani concepts and the approved captures ([specs/DESIGN_RESEARCH_PLAN.md](specs/DESIGN_RESEARCH_PLAN.md)).
