# School connections, step 1: independent review

Revision 2bd0314 against 3ff2a35, 2027-01-02. Depth: critical (stored format, port, public fixtures).

**Verdict: PASS with conditions** (1 and 2 below, both small).

## Findings

Before the merge
1. `crates/tabula-core/src/mutations/mod.rs:189-192`: `CreditsInvalid` was put between `WeightInvalid` and its comment. The comment on weights now stands on `CreditsInvalid`, and `WeightInvalid` has none. Move the two new lines above the comment on weights.
2. `crates/tabula-core/src/credits.rs:57` (`credit_totals`): no test fails when deleted subjects are counted. A deleted course would then stay in "9 of 25" unnoticed. The code is right; add one deleted subject with credits to `tests/credits.rs`.

May wait
3. `crates/tabula-school/src/snapshot.rs`, `SchoolWeekCycle::anchor`: no test calls it; `Strict` changed to `Continuous` passes. Nothing uses it yet. Test it in step 3, before the planner does.
4. `crates/tabula-school/tests/golden.rs`: the golden data has no credits in a snapshot; only the hand-written test `credits_that_were_not_read_stay` covers them. The left-out scenarios hold 131 snapshots with credits. The small extra `1e-9` of the average is not tested either (the phones' own comment gives the reason for it).
5. `apps/desktop/src/lib/views/SubjectDialog.svelte:62-65`: with an error under the number, "Credits earned" slides down to the height of the message. Align it to the field.
6. The same form shows a stored 7.5 as "7.5" in Slovak too, where the phones write "7,5". `SubjectForm::of` uses the text form of the grade field, so change both or neither. Typing either form works.
7. `apps/desktop/src/lib/views/Exams.svelte:99`: "6 credits, Earned" has a capital after the comma. The phones show a seal and the word apart.
8. A subject with credits but without a grade counts in "9 of 25" and its credits are seen only in its form. The phones also show them on the subject's page.
9. Identifiers are compared by their bytes, as in the Kotlin twin. Swift treats a composed and a decomposed "é" as equal. Only a school that changes the form of its own identifiers would show a difference; no change proposed.

## Fidelity

- Read line by line against `SchoolSnapshot.swift`, `SchoolNumber.swift`, `Credits.swift` and the IDs of `SchoolSyncPlanner.swift` (mobile `9c24fe6f`, the head of its main branch): same names, keys, optional parts, order of steps and limits. Nothing redesigned, except finding 9.
- The 25 scenarios and the 14 databases are bytes of the phones' `school.json`.
- A temporary test, not kept, ran **all 161** scenarios: 348 snapshots came back byte for byte, 59 `kept` answers and 207 derived IDs were equal, 44 databases byte for byte, 15 rows of credit sums equal; no difference. The steps into the student's own timetable (129) do not record `kept`, so there only the snapshot was compared.
- Of the scenarios left out, "EduPage fixture", "UIS" and "Random AIS" would also have tested `keeping_unread` (7 more answers), and "Own timetable", "Own credits", "MAIS credits" and "Random own timetable" the credits. Step 3 cannot be proven without the last group; the question in the implementer's notes (item 4) must be answered first.
- One line broken at a time, in a copy, 17 times: 14 were caught, 3 not (findings 2, 3, 4).

## Privacy of the fixtures

Every text in `tests/fixtures/school` and in the 13 new or changed files of `mobile-golden` was extracted and searched, including the calendars stored as Base64 (1603 pieces) and the two compressed share links. Long random texts were searched by pattern, names and words read. **Nothing of a real person, account or school system was found**: no e-mail address, telephone, birth or student number, cookie, token or session. Addresses are only `feeds.example.edu`; schools are `skola-1` to `skola-3`; teachers are invented sample names. gitleaks: nothing.
Public abbreviations and codes that appear: "FIIT" (sample timetable, there before this step), the course prefix "KX" (`credits.json`), and the course code "2619611" (`scenarios.json`).

## Stored format

- Two optional fields as on the phones. The amendment in DATA_MODEL is marked as approved by the owner on 2027-01-02, and nothing else in that document changes.
- No new schema number is right: a record is stored as its JSON, and unknown keys are kept and written back.
- **Older build:** the core and store of 3ff2a35 pass all their tests, store and backup included, on the new golden files. The claim is confirmed.
- Limits: 6001 and -1 are kept, reported as an error and read as none; 7.5 as a stored number is refused; typed "60.01", "61", "-1", "6.005" and "x" are refused; `creditsEarned: false` from elsewhere is kept as it is and never written by the app. A text in place of the number was judged by reading only.
- Two forms opened at once keep both changes (test). Two devices: by reading, through the merge by field that all fields use; not tried.
- Backup carries both fields (test); the bindings are up to date after the tests.

## In the app

Fixture `university`; English and Slovak, light and dark, 1280 and 600 px. No sideways scrolling, no cut text.
- Grades: 82.63, credit-weighted 86.43, 9 of 25; the subject without credits shows none, and the note says that it is left out. With 7.5 credits not earned: 86.83 and 3 of 26.5, checked by hand.
- By keyboard: "60,5" and Enter give the message, tied to the field, which keeps the focus; "7,5", Tab, Space and Ctrl+Enter save; Ctrl+Z brings back 9 of 25.
- Fit to show the owner. Pictures: `credits-grades.png`, `credits-subject-form.png`.

## Gates

Rust 721 passed, 19 ignored; clippy and fmt clean; check-deps, lint, check and node (280) pass; `cargo deny` for the new crate passes. The crate has no `unsafe`, network, file or clock use and depends on `tabula-core` alone. The eleven texts are equal to the phones' in all 13 languages.
`long_text_takes_linear_time` is not this step's fault: it passed here and failed once with the previous revision's code on a busy computer. It compares two single timings; take the best of several runs for each.

## Not checked

macOS, `tools/core-compare`, a real merge between two devices, a screen reader. Three starts of the app were used; two of them ended early through mistakes in the review script.
