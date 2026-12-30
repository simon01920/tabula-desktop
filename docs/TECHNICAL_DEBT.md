# Technical debt

Intentional compromises, each with the condition that triggers the follow-up. Planning-stage entries only.

| # | Compromise | Why accepted | Follow-up when |
|---|---|---|---|
| 1 | Secret-scan hook is a plain script in `.githooks/` (set with `git config core.hooksPath`), not the `pre-commit` framework | No Python 3 on the Windows side; one script does the job | A second hook is needed |
| 2 | CI secret scan uses the hosted gitleaks action | Free for a personal repository | The repository moves to an organisation (the action then needs a licence key) |
| 3 | CI actions are pinned by tag, not by commit | No remote exists yet | Pin by commit when the remote is created |
| 4 | P0 screenshots were partly read as downscaled contact sheets | Enough for tokens that also exist in code | Before M1 UI: view the wide-layout and empty-state gaps listed in [DESIGN_LANGUAGE.md](DESIGN_LANGUAGE.md) |
