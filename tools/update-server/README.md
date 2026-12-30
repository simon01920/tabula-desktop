# tabula-update-server

Test only. A small update host for the tests of [UPDATES](../../docs/specs/UPDATES.md) §8. It listens on `127.0.0.1` with a free port and ends when the test drops it. Nothing in the app depends on it (it is a `dev-dependency`).

- `Server`: answers each path with an `Answer`. Besides a file, it can send an error, a redirect, too few bytes, bytes without end, slow bytes, or nothing at all.
- `Key`: a throw-away key pair, made in memory by each test. **No key is ever written to a file or the repository.** Signatures have the form that `tauri signer sign` writes.
- `Release`: a manifest with sensible values, signed into the envelope of UPDATES §3.3. A test changes one value to get an attack.

Real installations (tests 9, 11 and 13) will need a program that runs beside the installed app; it can be a small `main` around `Server`. Not built yet.
