# Technical debt

Intentional compromises, each with the condition that triggers the follow-up. Planning-stage entries only.

| # | Compromise | Why accepted | Follow-up when |
|---|---|---|---|
| 1 | Secret-scan hook is a plain script in `.githooks/` (set with `git config core.hooksPath`), not the `pre-commit` framework | No Python 3 on the Windows side; one script does the job | A second hook is needed |
| 2 | CI secret scan uses the hosted gitleaks action | Free for a personal repository | The repository moves to an organisation (the action then needs a licence key) |
| 3 | **Closed 2026-12-30.** CI actions were pinned by tag, not by commit | — | All actions in both workflows are pinned by commit; each commit was checked to exist before the first push |
| 4 | P0 screenshots were partly read as downscaled contact sheets | Enough for tokens that also exist in code | Before M1 UI: view the wide-layout and empty-state gaps listed in [DESIGN_LANGUAGE.md](DESIGN_LANGUAGE.md) |
| 5 | `specs/DATA_MODEL.md` §6.1 does not yet list the columns the store added in review (note `void` reason and time, quarantine state, arrival order, `search_pending`, the write counter) | The store's README is the accurate description for now | Before the M1 notes workstream starts: bring §6.1 in line with `crates/tabula-store` |
| 6 | The store's lock on macOS is written but unverified | No Mac on hand; CI has not run yet | First green macOS job in CI |
| 7 | `lesson_work::lesson_work` in `tabula-core` keeps a resolver argument it no longer uses | Removing it during a running review of the app would have changed the app's four calls | Remove it with the next change to the app's commands, before the crate's first release |
| 8 | `drain_pending` in `crates/tabula-notes` works around text hidden by `yrs` 0.28.2 (y-crdt #779, fixed by #780) | The fix is not in a release yet | A `yrs` release passes the shuffle test: remove the workaround |
