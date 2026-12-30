# Tabula Desktop UX principles

**Status: planning. Nothing here is implemented or tested.**

Each rule separates **Observed** (what a public source or the mobile app shows) from **Proposed** (our desktop decision and how to check it). An observed source supports a direction; it does not prove our design works. Third-party pages were read on 2026-12-29 through a summarising tool, so reopen them before quoting or relying on detail. Mobile paths are relative to the `tabula-app-ios` repository. School content in examples is invented.

Visual rules are in [DESIGN_LANGUAGE.md](DESIGN_LANGUAGE.md). Checks that need people use small informal tests (about 5 students); counts marked "in test" are targets, not results. No telemetry is assumed.

## 1. First run works without an account

| | |
|---|---|
| Observed | An onboarding study favours putting off account creation: https://growth.design/case-studies/trello-user-onboarding. Mobile onboarding asks school type, start mode, week and lesson times, offers "Just look around" with sample data and "I'll do this later", with no sign-up (`App/Sources/Onboarding/`) |
| Student problem | A sign-up wall between install and seeing a timetable |
| Flow | Install → school type → set up, import a backup, or try the sample → Today |
| Proposed UI | Data is local by default. At most 3 skippable steps, each saying why it asks. Accounts are optional and mentioned only where sync or sharing needs one. Sample data carries a permanent banner with "Remove" |
| Check | Today is reachable with no account and no network. Median first run under 2 minutes in test |

## 2. Never a blank page

| | |
|---|---|
| Observed | Starting users on a filled item rather than an empty one: https://growth.design/case-studies/trello-user-onboarding |
| Student problem | "Where do I start?" at the beginning of a lesson |
| Flow | Today or grid → Maths lesson → New note |
| Proposed UI | The note opens titled "Maths, Tue 13 Oct", subject already set, cursor in the body, with a one-line hint about `/`. Every empty screen names what goes there and offers one action |
| Check | No typing or choosing needed before the first body keystroke. Every list and view has a designed empty state |

## 3. `/homework`: one sentence, a task due next lesson, confirmed as chips

| | |
|---|---|
| Observed | Todoist highlights a date it detects while typing and lets the user click to undo the recognition: https://www.todoist.com/help/articles/introduction-to-dates-and-time-q7VobO. Mobile quick entry defaults the subject to the current or next lesson and offers due "Next lesson" (`UI/Tasks/TaskQuickEntry.swift`) |
| Student problem | Homework is announced in the last minute; forms are too slow |
| Flow | In a note: `/homework worksheet 3 on fractions` → chips → confirm. When text follows the command on the same line, the slash menu treats it as the title, not as a filter |
| Proposed UI | Before saving, editable chips show **Maths** · **Homework** · **Due next lesson (Thu 15 Oct, period 2)**. A typed date ("Friday") replaces the default and is highlighted; one click turns it back into plain title text. No guessable subject: the subject chip asks. No next lesson: the date chip says so and offers a picker. Cancelling leaves the typed text in the note |
| Check | Under 10 seconds from `/` to saved, keyboard only. Parser tests cover week A/B, cancelled lessons, holidays and year end. Nothing is created before confirmation |

## 4. One task record, shown everywhere

| | |
|---|---|
| Observed | Craft gathers tasks written inside documents into task views and carries overdue ones forward: https://craft-support.mintlify.app/en/plan-and-do/tasks/tasks-views. Mobile has one task list, also surfaced on Today and lesson detail |
| Student problem | Homework written inside notes gets lost; two copies disagree |
| Flow | Task created in a note → appears on Today, in Tasks and on the lesson → ticked anywhere |
| Proposed UI | The note block references the task id and holds no copy of its state. A plain checklist stays plain until the user turns it into a task. Deleting the block asks nothing and keeps the task; deleting the task leaves a visible "deleted task" placeholder with restore |
| Check | Ticking in any place updates all others at once. A test asserts one stored record per task |

## 5. The command palette finds things; find-in-page finds words

| | |
|---|---|
| Observed | Notion separates search/recent from in-page find: https://www.notion.com/help/keyboard-shortcuts. Craft documents name search, content search and find in page: https://craft-support.mintlify.app/en/organize-and-find/search. Scoped search should be labelled and easy to widen: https://www.nngroup.com/articles/scoped-search/ |
| Student problem | "Where was that note about osmosis?" |
| Flow | Palette from anywhere; find-in-page inside a note ([SHORTCUTS](specs/SHORTCUTS.md)) |
| Proposed UI | Palette searches everything by default: recents before typing, then results grouped Notes, Tasks, Lessons, Subjects, Commands, each command showing its shortcut; the same key closes it. Find-in-page is a small bar labelled "In this note" with a "Search everywhere" button that keeps the query |
| Check | A known item is opened in under 3 seconds in test. Each scope's label is visible while typing |

## 6. The present moment is the loudest thing

| | |
|---|---|
| Observed | Mobile gives NOW its own colour and shape, a ringed current lesson and a red now-line (`UI/Components/NowMarker.swift`, `App/Sources/Timetable/`); Today leads with the current or next lesson (`App/Sources/Today/`) |
| Student problem | "What is now, where do I go next, how long is left?" |
| Flow | Open the app or glance at the window |
| Proposed UI | Today is the default screen: NOW, room, time left, next lesson, then what is due. Before school, in a break, after school and on holiday each get their own honest sentence. Yellow is used for nothing else |
| Check | Room of the next lesson answered from the launch screen with zero clicks. State updates within a minute of the boundary, including after sleep, midnight and time-zone change |

## 7. Writing is calm; the timetable is dense

| | |
|---|---|
| Observed | Mobile screens are low-density except the grid, which packs colour, code, room and badges (`App/Sources/Timetable/DayPeriodGridView.swift`). iA Writer's focus mode dims surrounding text and keeps typewriter scrolling separate: https://ia.net/writer/support/editor/focus-mode/focus-mode-windows |
| Student problem | Clutter distracts while writing; sparseness hides the week |
| Flow | Note ↔ timetable |
| Proposed UI | Editor: one capped column ([DESIGN_PROPOSAL §3](DESIGN_PROPOSAL.md#3-layout-preferred-and-alternative)), one quiet toolbar row that is always visible, block handles on hover or focus, a focus mode that hides the sidebar and other chrome and fades the toolbar (still reachable by pointer or keyboard). Timetable: whole week visible, full cell information, legend on demand |
| Check | Focus mode toggles in one action with no text reflow. A 5-day, 8-period week fits a 1366 × 768 window without scrolling |

## 8. Every action has a keyboard path

| | |
|---|---|
| Observed | Notion offers slash commands, Markdown shortcuts and block keys: https://www.notion.com/help/keyboard-shortcuts. Craft's slash menu filters and navigates by arrows: https://craft-support.mintlify.app/en/introduction/slash-menu. WCAG 2.2 SC 2.1.1 and 2.5.7: https://www.w3.org/TR/WCAG22/ |
| Student problem | Reaching for menus loses the thread of a lecture |
| Flow | Type, format, insert, move, tick, navigate |
| Proposed UI | `/` menu filters as typed, shows only what applies here (table commands only in tables) and at most about 10 items before typing. Markdown shortcuts for headings, lists, to-dos, quotes. Context menus open from the keyboard. Keys are listed in [SHORTCUTS](specs/SHORTCUTS.md). Anything draggable also has move commands |
| Check | A scripted pass creates a timetable entry, a note with every block type and a completed task with no mouse |

## 9. Return the student to where they were

| | |
|---|---|
| Observed | Craft keeps sidebar arrangement per device: https://craft-support.mintlify.app/en/introduction/navigation |
| Student problem | Reopening the laptop and hunting for the lecture note |
| Flow | Close or sleep → reopen; go into a detail → back |
| Proposed UI | Restore window size, sidebar, open note, scroll and caret, grid week. Back and forward restore scroll and selection. Exception: if the day has changed, Today and the grid jump to now |
| Check | Kill and relaunch: same note, same caret. Back from a detail lands on the same row |

## 10. Destructive actions can be undone

| | |
|---|---|
| Observed | Mobile shows an Undo toast for tasks, confirms deletes with their impact, never deletes the last timetable, and writes a safety copy before a restore that replaces (`App/Sources/Tasks/`, `App/Sources/Settings/SettingsBackupView.swift`) |
| Student problem | One wrong key loses a term of notes |
| Flow | Delete a note, task, subject; replace from backup |
| Proposed UI | Small deletes act at once with Undo. Notes and tasks go to "Recently deleted" for 30 days. Deleting a subject or timetable states what goes with it. Permanent deletion is the only path without undo and says so |
| Check | Every delete in a test list is recoverable or preceded by a confirmation naming the loss. Restore returns the item with its links |

## 11. Never destroy what this version cannot show

| | |
|---|---|
| Observed | Notion's public block model includes an `unsupported` type: https://developers.notion.com/reference/block |
| Student problem | An older app opens a newer note and silently drops content |
| Flow | Open, edit, save across versions |
| Proposed UI | Unknown blocks show a placeholder ("Made with a newer version") that can be moved or explicitly deleted, and are saved untouched |
| Check | Round-trip test: unknown block data is byte-equal after editing around it |

## 12. Say honestly what needs a connection

| | |
|---|---|
| Observed | Mobile's holiday lookup has loading and offline/error states, and an unavailable model download is shown disabled (`App/Sources/Settings/`). Mobile's sync options differ by platform and there is no cross-platform sync |
| Student problem | School Wi-Fi drops; a spinner that never ends looks like lost work |
| Flow | Sync, share, holiday lookup, sign-in while offline |
| Proposed UI | Local features never mention the network. Online ones are labelled before the click; offline they stay visible, disabled, with the reason and "Retry". Sync shows last successful time, never a fake "synced". Features not yet available are not presented as working; a backup file is offered to move data without an account |
| Check | With the network off, every screen is usable or says why not. No endless spinner: every request has a timeout and message |

## 13. Upgrade prompts never block local work

| | |
|---|---|
| Observed | Transparent trial and price terms: https://growth.design/case-studies/trial-paywall-challenge; show limits where the user meets them: https://growth.design/case-studies/zapier-upgrade. Mobile code has a Pro tier but no purchase screen |
| Student problem | Fear of a surprise charge or of notes held hostage |
| Flow | User reaches for a Pro feature |
| Proposed UI | The plans are Free, Pro and Ultra. A small plan mark sits beside the item; details only when chosen, with visible Close, price and renewal in body-size text, no countdowns. Dismissed stays dismissed. Existing data is always readable, editable and exportable |
| Check | No prompt appears at launch or while typing. With no entitlement, all own data opens and exports |

## 14. Flashcard review has a finish line

| | |
|---|---|
| Observed | Study notes on habit loops and on showing incomplete work, both warning against pressure: https://growth.design/case-studies/duolingo-user-retention, https://growth.design/case-studies/zeigarnik-effect. Mobile has no flashcards (new) |
| Student problem | An endless or guilt-inducing review queue gets abandoned |
| Flow | Today shows "12 cards due" → review → "Done for today" |
| Proposed UI | Cards come from blocks the student marks (a toggle: "What is osmosis?" / hidden answer). Flip, grade and take back a grade from the keyboard ([SHORTCUTS](specs/SHORTCUTS.md)), progress "7 of 12", leave and resume any time. No streak penalties. A reminder is offered only after a first finished session, saying exactly what will arrive (https://growth.design/case-studies/hopper-permission-requests-ux) |
| Check | A session runs keyboard only and ends on a clear end screen. No permission prompt before the first session ends |

## 15. Sign-in is one card with one next step

| | |
|---|---|
| Observed | Craft documents an emailed code plus provider buttons: https://support.craft.do/en/introduction/account-setup/create-account. An onboarding study suggests deep-linking to the inbox: https://growth.design/case-studies/sniper-link. Mobile has no account system (new) |
| Student problem | Forgotten passwords and detours on school computers |
| Flow | Turn on sync → card → signed in → back to the same place |
| Proposed UI | Accounts are optional. No password is needed by default: email field for a 6-digit code or link, Google, Apple, and a "Not now" that returns to work. A password is optional: set in account settings, used through "Use a password instead" on the card, reset by email. The code field accepts paste and autofill. Errors say what to do |
| Check | No more than one decision per state; full flow by keyboard; meets WCAG 2.2 SC 3.3.8 (accessible authentication) |

## 16. Put school first and keep the sidebar short

| | |
|---|---|
| Observed | Notion shows Favorites only once something is starred, with resizable, hideable sidebar: https://www.notion.com/help/navigate-with-the-sidebar. Mobile has five tabs: Today, Timetable, Tasks, Exams, Settings |
| Student problem | Deep page trees bury today's work |
| Flow | Move between areas; find a subject's notes |
| Proposed UI | Today, Timetable, Tasks, Exams, then Subjects (each holding its notes); Favourites appears after the first star. The sidebar can be hidden. One window, back and forward; tabs only if asked for |
| Check | Any subject's latest note within 2 clicks |

## 17. Ask for permissions at the moment of need; keep the tray a glance

| | |
|---|---|
| Observed | Mobile explains reminders in context before the system prompt (`App/Sources/Reminders/UI/`). Windows guidance for tray icons and toasts: https://learn.microsoft.com/en-us/windows/win32/shell/notification-area (legacy), https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-ux-guidance. Apple on menu bar extras, including the user choosing whether one is shown: https://developer.apple.com/design/human-interface-guidelines/the-menu-bar |
| Student problem | Blanket prompts get denied; the next room is needed without opening the app |
| Flow | First dated task → offer reminder; tray icon → next lesson |
| Proposed UI | Reminders are offered after the first dated item, with the actual time shown. The tray icon is on by default with a switch in Settings, a glance only and never the only route. M0: native tray menu and tooltip with the next lesson. M2, optional: a "Now and Next" popover. State plainly if reminders need the app running |
| Check | No permission prompt at first launch. The switch removes the icon. Every tray action also exists in the window |

## 18. Accessible by default: never colour alone, WCAG 2.2 AA

| | |
|---|---|
| Observed | WCAG 2.2: https://www.w3.org/TR/WCAG22/. Mobile picks black or white text on subject colours, strikes through cancelled lessons, honours Reduce Motion and falls back to lists at large text (`CORE/Theme/Contrast.swift`, `App/Sources/Timetable/`) |
| Student problem | Colour-blind, low-vision, keyboard-only or screen-reader users lose information |
| Flow | All |
| Proposed UI | State = colour plus icon, shape or word. Single-key shortcuts work only while their list has focus and can be switched off in Settings (SC 2.1.4; keys in [SHORTCUTS](specs/SHORTCUTS.md)). Text 4.5:1 (large 3:1), controls and state marks 3:1, including on user-chosen colours. Visible focus, not hidden behind panels. Targets at least 24 × 24 px. Zoom to 200 % with reflow (the timetable grid follows the one rule in [DESIGN_PROPOSAL](DESIGN_PROPOSAL.md) §3). Grid exposed as a table with meaningful cell names. System reduced-motion and contrast settings honoured |
| Check | Automated contrast tests over all tokens and palettes; keyboard-only pass; NVDA and VoiceOver pass; greyscale screenshot still readable; SC 1.4.1, 1.4.3, 2.1.4, 1.4.10, 1.4.11, 2.4.7, 2.4.11, 2.5.8 reviewed before each release |

## Open questions

| Question | Affects |
|---|---|
| Do reminders need a background process? | 17 |
| No public study was found on forms or empty states in school apps, or on a "next lesson" tray pattern; rules 2 and 17 are partly inference | 2, 17 |
