# Call once (KI-51): state of the work

- Done: `src-tauri/src/once.rs`, honoured in the macro `commands!`; one ID per call in `lib/commands.ts`; SECURITY §4.2; the row KI-51.
- On the old code 4 of the 5 tests in `commands/tests/once.rs` failed (a website was refused before too), and the flood in `embeds-in-app.mjs` made 315 pages of 300 (56 failed requests). On the new code all pass, and the flood made 300 (66 failed requests).
- Open: a review. Not covered: Tauri's own window commands (maximise could toggle twice), macOS.
