# Desktop navigation and screens

Status: **the visual direction is approved** (owner, 2026-12-30, [DECISIONS.md](DECISIONS.md)); nothing is implemented. This document decides where things are and how a student moves. Every size, colour and component state is in [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md) and only there. Evidence for the mobile identity: [DESIGN_LANGUAGE.md](DESIGN_LANGUAGE.md); reasons: [UX_PRINCIPLES.md](UX_PRINCIPLES.md); keys: [specs/SHORTCUTS.md](specs/SHORTCUTS.md).

Each screen carries one label:

| Label | Meaning |
|---|---|
| APPROVED | drawn as a concept and named in the owner's approval: sign-in, Today, timetable, subject, all notes, note, tasks; and, by later decisions of the same day, the lesson countdown, exams and absences (both "as drawn") |
| PROPOSED | described here, not drawn |

Text sketches below show content and order, not proportions. All school content is invented.

## 1. One rule for translating mobile to desktop

| Mobile | Desktop |
|---|---|
| Tab (Today, Timetable, Tasks, Exams, Settings) | Sidebar item; Settings is an icon in the sidebar's footer |
| Pushed screen | Page with back and forward; a note shows a breadcrumb |
| Sheet (lesson, task, exam detail) | **Inspector**: a panel on the right, an overlay when the window is narrow |
| Swipe action | Context menu, a row in the inspector and a keyboard shortcut |
| Full-width pill button | Normal pill button; one primary action per region |
| Widgets, Live Activity | Lesson countdown in the window; tray "Now and Next" |
| Siri / Control Centre "Add homework" | Global quick-add hotkey and tray item |

Everything else carries over: subject colour with emoji and short code, the yellow highlighter for the present moment only, red for overdue and cancelled, blue for actions, plain sentences, and the app's own words (Today, Timetable, Tasks, Exams, Lesson, Period, Week A).

## 2. Navigation map

```
▣ ◂ ▸                 [ Search or jump to            Ctrl K ]              🔔 ▣  –  □  ×
[2.B] Trieda 2.B ▾    ⊕ Page title                      views, tools   ┌ Inspector ──────┐
✎ New page            ──────────────────────────────────────────────   │ details of the  │
                      content                                          │ selected thing  │
☀ Today                                                                │                 │
▦ Timetable                                                            │                 │
☑ Tasks           3                                                    │                 │
🎓 Exams                                                                │                 │
  Absences            (when tracking is on)                            │                 │
▤ All notes                                                            │                 │
Subjects                                                               │                 │
  📖 Slovenský jazyk ▾                                                  │                 │
       Literárne druhy                                                 │                 │
  📐 Matematika …                                                       │                 │
Starred               (hidden when empty)                              │                 │
Years                 (hidden without earlier years)                   │                 │
─────────────────                                                      │                 │
⚙ 🗑    Saved locally                                                   └─────────────────┘
```

- **Workspace switcher (top).** The active timetable, by class. Its menu holds the other timetables and, when signed in, the account.
- **Main views.** Today, Timetable, Tasks, Exams (with Grades as a view inside, as on mobile), Absences and All notes. Absences appears only when absence tracking is on, as on mobile.
- **Subjects.** In the order the student set on mobile. Each opens to its pages; the caret appears on hover and focus.
- **Starred.** Any page or subject. It replaces the working name "Favourites".
- **Years.** Earlier school years (the archive), one row each. They were planned inside the switcher; the approved screens show them in the sidebar, which makes an old notebook two clicks away.
- **Lesson countdown.** During a lesson or break, one fixed row above the footer (§4.14). The subject list folds to "N more" to make room.
- **Footer.** Settings, Recently deleted, and the storage line. It says where the data is ("Saved locally"), and with an account the last successful sync.

**Not drawn, placed here (PROPOSED):**

- **Review** (flashcards due): a row after Exams with its count, shown once the first card exists. Ctrl/Cmd+5 opens it either way.
- **Daily notes:** "Daily note" in the menu of **New**, a filter in All notes, and a link on Today. No own sidebar row, because the approved sidebar is already full at 640 px height.
- **Templates:** in the menu of **New**. **Recently deleted** opens as a filter of All notes.
- **Settings:** a page on Windows; on macOS also from the app menu as its own window.

Routes: `today`, `timetable/{view}/{week}`, `tasks/{view}`, `exams/{upcoming|past|grades}`, `exam/{id}`, `absences/{summary|lessons}`, `review`, `notes/{layout}`, `subject/{id}/{pages|type|homework|exams|lessons}`, `page/{id}`, `page/{id}/{quiz|map|web}/{itemId}`, `daily/{date}`, `search?q=`, `archive/{timetableId}`, `settings/{section}`, `welcome/{step}`. Every route is restorable: reopening the app returns to the last route with its scroll position and caret.

## 3. Layout: preferred and alternative

**Approved: sidebar + page + collapsible inspector**, under one title bar that belongs to the window. The backdrop, the translucent panels, the widths, the breakpoints, the minimum window and the one rule for the timetable grid are in [DESIGN_SYSTEM §6](DESIGN_SYSTEM.md#6-layout).

- The inspector replaces every mobile sheet, so one component covers lesson, task and exam details, and the insert and format panel of a note.
- It is docked on wide windows and an overlay below; the sidebar becomes an overlay further down.
- A page that needs the whole width has no inspector: All notes.

**Alternatives considered before the approval:** a centred dialog instead of the inspector (loses "select a lesson and read it beside the grid"; it is what the overlay amounts to on a narrow window), and three permanent columns (squeezes the grid and the writing surface). Both are closed.

**Build order follows from this:** window, title bar, sidebar and page first; then the inspector as one component with two presentations; then the page sheet.

Why the minimum window is as low as it is: a 1366 × 768 laptop at 150 % scaling offers about 911 × 512 CSS px, and at 200 % about 683 × 384. App zoom of 200 % in a 1024 px window leaves 512 px. "Narrow laptop" for the acceptance demonstration: 1024 × 640 and 800 × 600 CSS px.

## 4. Key states

### 4.1 Today (APPROVED)

```
⊕ Tuesday 13 October                           Week B, seven lessons until 14:25
┌─────────────────────────────────────────────┬──────────────────────┐
│ [NOW] until 10:45                           │ cover of the linked  │
│ 📖 Slovenský jazyk a literatúra              │ page:                │
│    Room 214   Mgr. Horská   3rd period      │ Literárne druhy      │
│ 25 min left                  10:00 to 10:45 │ edited yesterday     │
│ ▓▓▓▓▓▓▓▓░░░░░░░░░░                          │                      │
│ [Open notes]  [Add homework]                │                      │
└─────────────────────────────────────────────┴──────────────────────┘
Rest of today              Timetable │ Due today                 All tasks
10:55 🧬 Biológia   next, in 35 min   │ ○ Lektion 3, 2 of 5 done
11:50 💬 Nemecký jazyk                │ ⚠ 1 overdue task  ›
…                                    │ Next exam: Organická chémia, 9 days
Recent pages: four covers                                       All notes
```

- The large card keeps the five mobile states: before school, in a lesson, break or free period, after school, day off or holiday. NOW appears only in a lesson.
- Selecting a lesson fills the inspector; at the start it shows the next lesson.
- **Open notes** (the default action) **resumes**, it does not create:
  - a page linked to this lesson opens at the last caret position;
  - otherwise the subject's most recently edited page opens, with a one-line bar: "Tue 13 Oct, 3rd period · **Link this page to today's lesson** · **New page**";
  - if the subject has no page, it offers **New page**, pre-titled, with the caret in the body.

  Nothing is written until the student types or chooses. Templates are applied only when chosen.
- Busy day: the due list shows five items and "Show all"; overdue stays one row, as on mobile.

### 4.2 Timetable (APPROVED)

- Two main views on the page: **Periods** (days as rows, periods as columns; the other orientation stays a setting) and **Times** (a calendar week with an hour axis, a "Due" row and the now-line). **Day**, **Tiles** and **List** stay for parity with mobile and open from the page's "⋯" menu (PROPOSED: not drawn).
- Header: week back, Today, forward; Week A / B when the timetable alternates. Choosing a letter goes to the nearest week of that kind, the current one first (PROPOSED).
- Click selects a lesson and fills the inspector: fields, change on this day, homework due, "Open notes", "Add homework", "Mark me absent", "Cancel this lesson", "Edit the change", and a month to jump by. Double-click or Enter opens the notes. A free tile adds.
- Current lesson: full colour inside the black and yellow ring; the number of the current period carries the highlighter. Past lessons step back, cancelled ones are struck through and marked.
- One badge per tile, in the mobile order; the rest is in the inspector.

**Busy week** (PROPOSED: six days, ten or more periods, double and overlapping lessons, several badges, a changed day) at 1024 × 640: a sixth row lowers the tiles to their minimum and the sheet scrolls; ten periods get about 65 px each, just above the minimum before the grid scrolls sideways; teacher, then room, then emoji are dropped; two overlapping lessons share the tile in lanes, a third is "+1". The list replaces the grid only by the one rule in [DESIGN_SYSTEM §6.2](DESIGN_SYSTEM.md#62-the-size-table).

### 4.3 Subject (APPROVED)

```
[optional cover picture]
🧬 Biológia                                     RNDr. Lesná   Room 214
[All pages] Lab  Homework 2  Exams 1  Lessons      ⇅ (▦ ▥ ☰) [New ▾]
Mitóza              Today, 4th period             13 October 2026
Stavba bunky                                       9 October 2026
Mikroskop: protokol   Lab                         25 September 2026
＋ New page
Earlier years:  Biológia in 1.B   23 pages                  2025/26
```

- **The subject is the hub.** Pages, homework, exams and lessons of one subject are tabs of one page. The inspector ("At school") holds the next lessons, open homework, the next exam and missed lessons, so there is no separate Overview tab.
- **All pages** as grid, preview cards or a plain dated list.
- **Lesson types** (Lab, Lecture, Seminar) are tabs after All pages, only when the subject has more than one type. This answers the reference of the class page found by type, without a database to build.
- **Lessons**: dated lessons, each with its page, absence mark and catch-up state (PROPOSED content). **Grades** of the subject: at the end of its Exams tab (PROPOSED).
- **Earlier years** links to the notebook of the same subject in an archived year.

### 4.4 All notes (APPROVED)

Every page of the year as preview cards in the subject's colour, as an even grid, or as a list with Lesson, Updated and Created. Filter by subject, type of lesson, year, daily notes and deleted pages; sort from the column heads or the "⋯" menu. No inspector.

### 4.5 Note (APPROVED)

The page is a sheet of paper on the glass, with the formatting bar floating at its top, the title, a row of links (subject, lesson, exam, "+ Link") and the text. The inspector has four tabs: **Insert** (drag or Enter), **Format**, **Style** (paper and width), **Info** (lesson, homework from this page, exam, outline, pages that link here).

- The formatting bar is always visible (required by the brief). The slash menu, the block menu and Markdown shortcuts do the same things from the keyboard. Commands: [specs/EDITOR.md](specs/EDITOR.md).
- A page can belong to several lessons and several exams.
- "Saved" appears only after the local database confirmed the write. Offline is a quiet state, never an error.
- **Focus mode** hides sidebar, inspector, title bar tools and countdown; the formatting bar fades until the pointer moves or it gets focus. Esc leaves it.

### 4.6 Homework from a sentence

Two paths, both ending in the same real task:

- **(a) The line is the homework.** With the caret in the line, type `/homework` (the menu opens at the start of a line or after a space). The line becomes a task block and its text becomes the title.
- **(b) A sentence inside a paragraph.** Select it and choose **Make homework** (shortcut, block menu or formatting bar). The sentence stays where it is; a task block is inserted directly below the paragraph with the selection as its title.

In both paths a row of editable chips appears first: **Title** · **Subject** (the page's subject) · **Due: next lesson, Fri 16 Oct** · **Type: Homework**. Tab moves between chips, Enter confirms, Esc cancels and changes nothing. After Enter a quiet toast says "Added to Tasks · Undo".

The task block's checkbox is the real task. The same task shows in Tasks, under the subject's Homework tab, on the lesson in the timetable (badge) and on Today when due. Opening it from any of those places offers the page it was written in, which returns to the block. Deleting the block asks nothing and keeps the task ("Task kept in Tasks · Undo").

"Next lesson" follows mobile: it is resolved once to a date and linked to that lesson; it does not move by itself (see [specs/DATA_MODEL.md](specs/DATA_MODEL.md)).

### 4.7 Tasks (APPROVED)

A line at the top adds a task and turns what was typed into chips. Views: **By due date** (Overdue, Today, Tomorrow, This week, Later, No date), **Board** (the same tasks in columns by due date), **By subject**, **Done**. A task written in a note carries a page icon. The inspector shows subject, due, type, reminder, the page it was written in (as its cover), steps and actions. Completing shows an Undo toast.

The board is a second look at one list, not a project tool: its columns are fixed and cannot be renamed.

### 4.8 Exams and grades (APPROVED)

Components: [DESIGN_SYSTEM §8.23](DESIGN_SYSTEM.md#823-exams-and-grades). **Several drawn parts have no data yet:** [DESIGN_SYSTEM §8.25](DESIGN_SYSTEM.md#825-what-data-the-exams-and-absences-screens-have).

- **Upcoming:** the next exam as a large card with days left, topics ready, "Revise …" and its linked page; the others below by time with their topic segments. Inspector: revision this week, a month with exam marks, average.
- **Past:** result or "Add grade".
- **Grades:** grades per subject, a scale and the average. It states how the average is made.
- **One exam** opens as a page: facts as chips, **Topics** with a "ready" tick and the linked note, **Revision plan** with dated sessions; inspector: days left, flashcards and quiz to practise, earlier exams of the subject.

### 4.9 Absences and catching up (APPROVED)

Components: [DESIGN_SYSTEM §8.24](DESIGN_SYSTEM.md#824-absences-and-catching-up). **Several drawn parts have no data yet:** [DESIGN_SYSTEM §8.25](DESIGN_SYSTEM.md#825-what-data-the-exams-and-absences-screens-have).

- **By subject:** three summary numbers (missed, excused, waiting for a note), a warning when a subject is over the limit, then per subject missed lessons, percentage, a bar with the student's own limit, and one sentence in words ("3 more allowed", "Over by 1 lesson"). The limit is a setting of the student, because schools differ; the text never claims what a school will do.
- **Missed lessons:** by day, with excused or "needs a note", and the catch-up state per lesson.
- **Catch-up page:** an ordinary note from a template, linked to that lesson: what was covered, textbook pages, own notes, homework. **Finishing it never changes the attendance**, and the page says so.
- A lesson is marked absent from its inspector, as on mobile.

### 4.10 First run (PROPOSED, after Craft's onboarding flow)

The owner chose Craft's second onboarding flow as the model: landing, sign-in card, code, name, workspace ready. What is taken is its order and its calm: one question per screen, the same card throughout, and a workspace that is never empty at the end. Only the last screen of that flow and two of its steps in other captures were seen; the rest is known from step labels, so the steps below are our own design. They use the scene and the card of the sign-in screen; the card changes its content, not its size or place.

| # | Step | Content | Leaving it out |
|---|---|---|---|
| 1 | Welcome | "Your timetable, homework and notes in one place." **Get started** | – |
| 2 | Sign in | the card of §8 | **Use Tabula without an account**, always visible; it leads to step 4 |
| 3 | Code | six digits; only with an email address | back, or another method |
| 4 | Name | "What should we call you?", first name; stays on this computer without an account | **Skip** |
| 5 | School | secondary school or university, class or year | **Skip** |
| 6 | Timetable | **Set it up**, **Import** (calendar file or link, share code, backup from the phone), **Look around with a sample** | **Later** |
| 7 | Ready | Today opens, filled with the student's or the sample timetable and one page, "How Tabula works", that can be deleted. Sample data has a banner with **Remove** | – |

- **No account wall.** Without an account no step is lost, and nothing asks again. The account can be made later in Settings.
- At most three questions (4, 5, 6), all with a way past.
- Closing the window in the middle keeps the answers and resumes at the same step.
- No tour over the interface, no permission request, no plan offer.

Every view has an empty state with one sentence and one action (no timetable, no lessons yet, no tasks, all done, no exams, no grades, no notes).

### 4.11 Long subject list, earlier years

The sidebar's list scrolls between its fixed top and footer; Starred holds the few that matter; the palette jumps to any subject. Order stays the student's own.

Opening an earlier year shows it in the same window with a banner ("Earlier year · 2025/26"). **Its notes stay editable**; the timetable and its planner data are read-only until restored. Search has an "Include earlier years" switch. Archiving, replacing or deleting a timetable never deletes notes.

### 4.12 Study tools

PROPOSED: not drawn. Features, models, limits and age rules: [specs/AI_STUDY_TOOLS.md](specs/AI_STUDY_TOOLS.md). This section only says where they are.

**One way in.** A group **Study** in three places with the same entries in the same order: the slash menu (after School), the Insert tab (after School), and the menu of a selection or page. "Flashcards" moves there from School, where the approved screen shows it, and appears in this group only.

| Entry | On this computer | With AI | Where the result lives | Where it opens |
|---|---|---|---|---|
| Flashcards | yes | Pro, Ultra | the subject's cards; the note shows a line with the count | **Review** in the page area |
| Quiz | yes | Pro, Ultra | a quiz block in the note | `page/{id}/quiz/…` in the page area |
| Mind map | yes | Pro, Ultra | a mind map block: an outline in the note, editable | the drawing in the page area, read-only |
| Summary | outline | Pro, Ultra | ordinary blocks in the note, marked as made by AI | in the note |
| Web page | – | Ultra | an attachment of the note, shown as a block | `page/{id}/web/…` in the page area |
| Audio | – | Ultra | an audio block with its own small player | in the note |
| Infographic | – | Ultra | an image block | in the note, larger in the page area |

**Everything opens in the page area**, where a note would be: same sidebar, same breadcrumb ("Biológia / Mitóza / Quiz"), back returns to the block. Never full screen, never another window (owner, 2026-12-30).

**Making something with AI** is always the same: choose the source → a dialog shows exactly what is sent, to whom, and what it costs of the allowance → **Send** → progress in the block's place, the rest of the app stays usable → preview → Keep, Try again or Discard.

**On this computer** comes first in every menu and is the default; "with AI" is the second choice beside it. **Smarter** is a switch in the send dialog, shown to Pro as an Ultra feature.

**An AI-written page:**

```
Biológia / Mitóza / Web page: Mitóza krok za krokom                      ☆ 🔔 ▣
┌──────────────────────────────────────────────────────────────────────────┐
│ Written by AI from your notes. Check it.   [Report a mistake] [⋯]        │  the app's own bar
├──────────────────────────────────────────────────────────────────────────┤
│ ┌──────────────────────────────────────────────────────────────────────┐ │
│ │ locked frame: scrolls inside itself, cannot reach the app or the net │ │
│ └──────────────────────────────────────────────────────────────────────┘ │
└──────────────────────────────────────────────────────────────────────────┘
```

"⋯" holds Make again (new charge) and Delete. The inspector shows the source blocks, the model and the date. The formatting bar and the insert panel are absent, because the page cannot be edited.

**Locked entries** stay in the list with a tag ("Ultra", "18+") and one sentence when chosen. Results already made stay usable on every plan.

**Where practice is offered:** the exam page ("Practise"), the subject's page, and Today when cards are due. Never as an interruption.

### 4.13 Read-aloud

PROPOSED: not drawn. Behaviour: [specs/READ_ALOUD.md](specs/READ_ALOUD.md) §5.4, [specs/EDITOR.md](specs/EDITOR.md) §2.3.

- **Start:** the formatting bar's "⋯" group, the context menu ("Read from here", "Read selection"), the palette, or the shortcut. Never by itself.
- **Controls:** a small reading bar at the bottom centre of the page sheet: previous sentence, play or pause, next sentence, speed, voice, close. It exists only while reading.
- **Text:** the current sentence has a quiet blue tint and stays in view unless the student scrolls.
- **First use:** the bar asks for the language pack: "Slovak voice, … MB, works offline afterwards. **Download**". Progress shows in the bar; writing goes on.
- **Voices** are managed in Settings, Read aloud.

### 4.14 Lesson countdown (APPROVED)

The owner chose the **sidebar foot row** (2026-12-30): above "Saved locally", on every screen, during a lesson or a break. It shows the subject, a thin progress line and the minutes left; in the last five minutes the minutes stand on the yellow highlighter; in a break it counts to the next lesson; outside lesson time it is absent. The subject list folds to "N more" so that nothing is covered. No hover card, no menu, no click action.

With the sidebar collapsed, a ring and the minutes stand beside the sidebar button. On Today the large card says the same; the row stays there too, so that it is always in the same place (PROPOSED). Specification: [DESIGN_SYSTEM §8.20](DESIGN_SYSTEM.md#820-lesson-countdown).

## 5. Finding things

| Need | Tool | Scope |
|---|---|---|
| Jump to a page, subject or view; run a command | Command palette, opened from the search field | Whole workspace. Opens with recent items; typing searches titles first, then content |
| Read all results with filters | "See all results" from the palette | Search page: type (notes, tasks, exams), subject, year |
| Find text in the open note | Find in page, with replace | This page only, labelled "In this note" |

Search is accent-insensitive (typing "ulohy" finds "úlohy") and highlights the match. On a note the breadcrumb takes the place of the search field; the palette still opens with its key and from the sidebar when it is an overlay (PROPOSED).

## 6. History, starred, tabs, windows

- **History:** back and forward across all routes.
- **Breadcrumb:** on notes and what belongs to them: Subject / Page (/ Subpage or study item). Exams and catch-up pages show a back link to their list.
- **Starred:** any page or subject; the group is hidden while empty.
- **Tabs: not in v1.** History, Starred and the palette cover returning to a page. Reconsider after M1 with real use.
- **Windows:** one main window in M0–M1. M2 adds "Open in new window" for a note (useful beside a PDF or a browser) and the small quick-add window opened by the global hotkey (tasks only). Each window type gets only the permissions it needs ([specs/SECURITY.md](specs/SECURITY.md)).

## 7. Shortcuts, menus, title bar, tray

- **Shortcuts:** the single table is [specs/SHORTCUTS.md](specs/SHORTCUTS.md). Shortcut labels in the concept screens are not binding; the ones that contradict the table are listed in [DESIGN_SYSTEM §8.11](DESIGN_SYSTEM.md#811-menus-and-popovers-editorslash-editorhandle-editortable).
- **Native menus:** macOS gets a full menu bar (App, File, Edit, View, Go, Format, Window, Help). Windows has no menu bar; the same commands live in "⋯" menus and the palette.
- **Title bar:** the approved screens draw one bar across the window, with the search field in its centre and the window buttons in it. On Windows 11 the application draws this bar itself. Known limitation: resting on the maximise button does not open the snap menu (Windows + Z does); that is accepted, see [DESIGN_SYSTEM §8.1](DESIGN_SYSTEM.md#81-title-bar-and-window-controls-shell).
- **Tray (one definition):**
  - M0: a **native tray menu and tooltip**. The tooltip names the next lesson. The menu shows the now and next lines, **Open Tabula** and **Quit**.
  - M2: **Add homework…** in the menu.
  - The tray icon is on by default and can be switched off in Settings.
  - Closing the window keeps the app in the tray only when reminders are enabled, and the first close says so. Quit always quits.

## 8. Sign-in card

APPROVED. Structure chosen by the owner ([DECISIONS.md](DECISIONS.md), 2026-12-30); scene, icon, wording and drawing are our own. One card with one next step: email and **Continue** (a 6-digit code and a link; no password needed), **Continue with Google**, **Continue with Apple**, "use a password instead", the optional "I am 18 or older" box, the legal line, and below the card **Use Tabula without an account**. All states: [DESIGN_SYSTEM §8.17](DESIGN_SYSTEM.md#817-sign-in-card). Account flows: [specs/SECURITY.md](specs/SECURITY.md).

The age box belongs to making an account. A student who signs in to an existing account and has confirmed before is not asked again (PROPOSED).

## 9. Acceptance walkthrough mapped to this design

| Step in the brief | Where it happens |
|---|---|
| Open the current lesson from Today or the timetable | Today's large card, **Open notes** (Enter), or Enter on the ringed tile |
| Resume the subject's notes | The page linked to the lesson opens at the last caret position; without a linked page, the subject's last edited page opens |
| Turn a sentence into homework due next lesson | Select the sentence → **Make homework** → Enter (path b); or `/homework` on its own line (path a) |
| Find the same task in Tasks and under the subject | Tasks › This week; Subject › Homework; both show the page it was written in |
| Returning to the page restores their place | Back returns to the block; reopening the app restores route, scroll and caret |
| Predictable with the keyboard | Every step above has a shortcut in the single table; no step needs the mouse |
| Realistic school week, narrow laptop window | Demonstrated with the synthetic secondary-school fixture at 1024 × 640 and 800 × 600 |

## 10. What is deliberately left out

General-purpose databases, chat, comments and collaboration, promotional panels, a tab strip, custom board columns, stickers and picture galleries.

**Changed by the approval:** document covers, card layouts and a task board were on this list. The approved screens contain all three in a limited form: a cover is the subject's colour around a live preview (and one optional picture on a subject's page), cards are a layout of the same page list, and the board has fixed columns.

## 11. Open choices for the owner

| # | Choice | Recommended | Why |
|---|---|---|---|
| 1 | First layout of a subject's pages: grid, preview cards or dated list | dated list for a subject, preview cards for All notes; then the student's own choice | the concept showed cards in light and a list in dark; a layout must not depend on the theme |
| 2 | Cover picture on a subject's page | off at first, can be switched on per subject | it takes 168 px; pictures other than our own drawings raise licence questions |
| 3 | Timetable colours: Soft or Full as default | Soft, with Full in Settings › Appearance | the current lesson stands out; Full is closer to the phone |
| 4 | Two "create" buttons on one page (the "+" tile and **New ▾**) | keep both where New has kinds or templates; elsewhere only the tile | Tasks, Exams and Absences are drawn and approved with both; the question is about other pages |
| 5 | Review in the sidebar | shown once the first card exists | keeps the approved list short |
| 6 | Paper of a page: plain, or tinted by subject, for new pages | plain | the frame already carries the colour |
| 7 | Formatting bar: the short set as drawn, the rest behind "⋯" | as drawn | [EDITOR §3](specs/EDITOR.md#3-toolbar) lists more groups in the row; it must then be revised |
| 8 | Tray popover "Now and Next" | leave out | the countdown and the tray tooltip cover it |
| 9 | Absences, wording: "3 more allowed" (drawn, approved) or "3 more before the limit" | "before the limit" | the limit is the student's own; "allowed" sounds like the school's permission |
| 10 | Absences: record "excused" and "waiting for a note"? | yes, as one field on an absence, desktop first | two of the three large numbers and several labels depend on it; no record holds it today |
| 11 | Absences: limit as a number of lessons (as on the phone) or as a percentage of lessons held | number now, percentage later | the number works today; a percentage needs a rule for counting lessons held |
| 12 | Grades: store a scale (best, worst, words)? | yes, one scale per timetable | without it the app cannot say "Excellent" or which end is best |

What still lacks a specification (drag and drop, several editor blocks, forms, find in page, reminders, Settings) is listed in [DESIGN_SYSTEM §12](DESIGN_SYSTEM.md#12-not-yet-specified).

Closed since: the place of the lesson countdown (sidebar foot row); Exams and Absences, built as drawn with the three summary numbers. Closed by the approval: inspector docked on wide windows; one title bar over the sidebar; subject notes as list *and* cards; room and teacher in the grid at full width.
