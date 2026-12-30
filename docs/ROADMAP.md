# Roadmap

Approved scope and progress. Detail and acceptance criteria: [PLAN.md](PLAN.md). Updated at every milestone report.

| Stage | Scope | State |
|---|---|---|
| P0 | Inspect mobile apps, references, services; set up the repository | Done 2026-12-29 |
| P1 | Decision package, reviewed (two independent reviews, PASS after one rejection cycle) | Approved by the owner 2026-12-30 |
| Track S | Toolchain, skills, design references, concept screens, visual approval | Done 2026-12-30. Banani was not used |
| M0 | Scaffold, core, storage, read-only parity, tray, editor validation spike | Built and reviewed ([report](reports/M0.md)); CI is green on Windows x64, Windows ARM64 and macOS. **Not formally closed:** the editor spike has not run on macOS, and one real sleep and wake is untested |
| M1 | Notes MVP in the approved shell | The shell is built and reviewed on `feature/shell`. Notes are not started |
| M2 | School workflows, flashcards, on-device quiz and mind map, read-aloud with natural voices, full planner editing, hotkey, notifications | In progress: 30 editing commands, reminder delivery on Windows, text expansion and the speech spike are done and reviewed; the planner screens are being built |
| M3 | Accounts, sync, entitlements, AI proxy with Normal and Smarter models, AI study tools (quiz, summary, mind map; pages, audio and infographics for Ultra), Stripe, importers, guides | Not started. The owner's Supabase project exists |
| M4 | Release for three architectures, final evidence | **Automatic updates and the release pipeline are pulled forward** (owner, 2026-12-30): specified in [specs/UPDATES.md](specs/UPDATES.md), not built. The rest is not started |

## Deferred or outside this release

| Item | Why | Revisit |
|---|---|---|
| Tabs | Not needed for the school workflows; add complexity. (Cards for notes were deferred here too; they are part of the approved design now) | After M1 use |
| DOCX import/export | Proposed for later; fidelity limits in [specs/EDITOR.md](specs/EDITOR.md) | Owner decision before M2 |
| OCR and photo timetable import on desktop | Needs an OCR engine choice and evidence for Slovak text | Owner decision before M2 |
| BYOK | Not approved; documented only in [specs/AI_AND_COSTS.md](specs/AI_AND_COSTS.md) | Any time |
| Mobile-side export changes, live migration, mobile cutover | Separate future mobile project | After M3 contracts are published |
| Loud alarms, phone silencing, watch, widgets, Focus filter | Mobile-only; desktop adaptations are in the parity matrix | — |
