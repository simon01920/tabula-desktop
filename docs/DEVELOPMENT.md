# Development setup

Status: M0 scaffold (plan approved 2026-12-30). Commands marked **PLANNED** do not work yet. See [TESTING.md](TESTING.md), [PLAN.md](PLAN.md), [SECRETS_MAP.md](SECRETS_MAP.md).

## Toolchain (checked 2026-12-30 on the Windows 11 x64 development PC)

| Tool | State |
|---|---|
| Git 2.55, GitHub CLI | installed |
| Node 24.4 | installed |
| pnpm 12.31.0 | installed; pinned by `packageManager` in `package.json` |
| Rust 1.101.0 via rustup, targets `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc` | installed; pinned by `rust-toolchain.toml` |
| cargo-deny 0.22.3 | installed (`cargo install --locked cargo-deny`) |
| gitleaks 8.30.1 | installed |
| Visual Studio 2022 (17.14) with MSVC C++ build tools | installed; an x64 debug build works, ARM64 build not tried |
| WebView2 runtime 159 | installed |
| Swift 6.4 inside WSL Ubuntu | installed; used only by `tools/merge-vectors` |
| Mac | none |

Tauri's Windows needs are MSVC C++ build tools and WebView2 ([prerequisites](https://v2.tauri.app/start/prerequisites/)). Build Windows targets **natively in Windows, not in WSL**. macOS builds happen only on CI macOS runners.

## First-time repository setup (works today)

```sh
git config core.hooksPath .githooks     # enables the secret-scan hook in a fresh clone
```

## Repository layout

See [ARCHITECTURE.md](ARCHITECTURE.md). Present after the M0 scaffold: `apps/desktop` (Svelte interface in `src/`, Tauri shell in `src-tauri/`), `crates/`, `scripts/`, `tools/`, `spikes/`, `tests/fixtures/`, `docs/`. Ignored, never committed: `.env*`, `reference/`, `design-refs/`, `.work/`.

## Everyday commands

Run from the repository root (in Git Bash, `export PATH="$HOME/.cargo/bin:$PATH"` if `cargo` is not found).

| Purpose | Command |
|---|---|
| Install frontend packages | `pnpm install --frozen-lockfile` |
| Run the app with live reload | `pnpm dev` |
| Debug build without installer | `pnpm tauri build --debug --no-bundle` |
| Build the interface only | `pnpm build` |
| Release build with installer, x64 | `pnpm tauri build` (**PLANNED**: not tried) |
| Release build, ARM64 | `pnpm tauri build --target aarch64-pc-windows-msvc` (**PLANNED**: not tried) |
| Regenerate TypeScript types from Rust | `UPDATE_BINDINGS=1 cargo test -p tabula-desktop` |
| All merge gates | `bash scripts/gates.sh` (see [TESTING.md](TESTING.md)) |
| Local Supabase | **PLANNED** (needs Docker; decide at M3) |

**Adding a command:** add it to the `commands!` list in `src-tauri/src/commands/mod.rs`, to `src-tauri/build.rs`, as `allow-<name>` in `src-tauri/capabilities/main.json`, and as a wrapper in `src/lib/commands.ts`. One test fails if any of the four is missing or out of date.

**A command that changes the planner** runs a function of `tabula_core::mutations` through `AppState::change` (see `commands/edits.rs`); there is no other way to the store. Its form gets a type in `commands/forms.rs`, with a limit for every text and list.

**Running with sample data.** Debug builds deliberately carry all of these switches; a release build has them only with the `dev-switches` feature, which nothing but `scripts/perf.mjs` turns on. Close any running instance first: the app is single-instance.

| Variable | Effect |
|---|---|
| `TABULA_FIXTURE` | `secondary`, `university`, another name in `tests/fixtures/mobile-golden`, or `empty`: loads that data into a temporary store. The real profile is never opened |
| `TABULA_NOW` | Milliseconds since 1970. The clock stands at that instant; with `TABULA_NOW_RUNS=1` it advances from there |
| `TABULA_TZ` | A time-zone name such as `Europe/Bratislava` |
| `TABULA_LAUNCH_SLOW` | Milliseconds the first answer of `today` waits: the launch screen stays that long, with its words from 1.5 s and the way out from 10.5 s (3000 or 12000, say) |
| `TABULA_LAUNCH_FAIL` | `1`: the first answer of `today` is an error of the store, and the launch screen says so at once. "Try again" then works |
| `TABULA_WINDOW_AT` | `second` (the first monitor that is not the primary one) or `x,y` in logical pixels, such as `100,-1100`: the window opens there and does not take the focus (checked on Windows only). Closing it always quits the app, and there is no tray icon. If there is no such place (no second monitor, coordinates on no monitor, another value), the app says so on stderr and exits with 1 |
| `TABULA_DICTIONARIES` | A folder with dictionary packs, as `tools/dictionaries` makes it, in place of the app's own |
| `TABULA_DICTIONARY_SITE` | `http://127.0.0.1:<port>`: with the folder above, the packs in its `catalogue.json` are offered and fetched from there, file by file as `<language>-<version>-<name>`. `tests/spell-in-app.mjs` makes both. Debug builds only; a build for users knows neither and talks to HTTPS alone |
| `TABULA_CALENDAR_FILE` | A path: the calendar file that the student "chooses" when one is imported; the system's dialog does not open. Debug builds only |
| `TABULA_UPDATE_FAKE` | A state of the updater to show, such as `ready`, `offline` or `security`; an unknown one prints the list. The update commands work and lead on, but nothing is fetched, written or installed. Without it a development build says `disabled` |

Every automated run on a developer's PC must set `TABULA_WINDOW_AT` (`render-check.mjs` and `perf.mjs` default to `second`); no test window may open on the primary screen. Set `TABULA_FIXTURE` with it, or the real profile and real notifications are used. With both, a test copy runs beside a normal one and neither touches the other.

**Automated runs create no tray icon and end cleanly.** Windows keeps the icon of a killed program until the mouse passes over it; on 2026-12-30 hundreds of them crashed the developer's taskbar. So `TABULA_WINDOW_AT` starts without a tray, and every script starts the app only through `scripts/test-copy.mjs`:

- `alone()` allows one test copy at a time on the whole PC. It waits up to 10 minutes for another one, then fails and names it. Every other `tabula-desktop.exe` counts, an installed one too; only the owner's try-out copy under `.work/tryout` does not, and it is never touched or started.
- `start()` refuses to run without `TABULA_FIXTURE`, a program without this rule, and one that is older than a file it was built from (Cargo's list beside it, `tabula-desktop.d`): build again.
- `end()` closes the window, which quits the app with code 0 as it does for a user; no switch is needed for that. It kills only after 20 s and says so, makes sure the process is gone, and removes its folders in the temporary directory. Call it in `finally`; Ctrl+C is covered. When the script itself is killed, its copy is killed with it, and the folders stay until a debug start finds them older than a day.
- With `TABULA_FIXTURE`, `TABULA_NOW` or `TABULA_TZ` the reminders are simulated and nothing is registered with Windows. Windows knows a test copy by the path of its program, so run it from the same target folder each time.
- `tauri dev` kills the app at every rebuild and so leaves an icon each time: set `TABULA_WINDOW_AT` and `TABULA_FIXTURE` for it too.

**How a copy is closed, and why.** `end()` sends the window the same request as its close button (`CloseMainWindow`) and repeats it every two seconds, because at first there may be no window. A copy with `TABULA_WINDOW_AT` never goes to the tray, so the request always means "quit". What the app then does depends on its state (`leave` in `src-tauri/src/lib.rs`):

| State | What comes before the end | At most |
|---|---|---|
| nothing open | nothing | – |
| open notes | the page stores them; a page that does not say within 3 s that it has heard is not waited for | until the student answers, when something cannot be stored |
| an update waits | the page is asked whether anything is unsaved (`update-prepare`), then the installation; the fake one takes a second and never succeeds | 10 s without an answer; until the student answers, when something is unsaved |

The question about the update used to be sent once. A page that was still loading never heard it, so the app stayed open for 10 s, and with `TABULA_UPDATE_FAKE`, which had no time limit, for ever: that was the copy of "updates hold the page" that had to be killed on a busy computer. The question is now repeated until it is answered, and the fake keeps the time limits of the real thing. `end()` waits 20 s: the app's own 10 s and as much again for a busy computer. **A copy that had to be killed still fails the run**, so leave nothing unsaved in a check; the app would rightly go on asking. `TABULA_UPDATE_FAKE=preparing` only shows that state; nobody works on it, so such a copy does not close by itself.

The five scripted instants of the school day are in `tests/fixtures/scenarios.json`. Always use `TABULA_FIXTURE` for tests and screenshots, `empty` for empty states.

**Checking the interface in the running app (Windows):** `node apps/desktop/tests/render-check.mjs` after a debug build; with `embeds` behind it only the websites in a note, and with `ONLY=webview-menu` before it only what Rust leaves of the web view's own menu (a test copy tells it on stderr and opens no menu). It is not part of `scripts/gates.sh`. It needs the `openssl` that Git for Windows brings, and asks no real website: the web view finds only `tests/hostile-site.mjs`, under every name that ends in `.example`.

**Updating an installed app:** only in CI, never on a developer's PC. `.github/workflows/update-install.yml` (started by hand; has not run yet) makes throw-away keys, builds three versions with the `dev-switches` feature and runs `apps/desktop/tests/installed-update.mjs`, which refuses to run anywhere else. Such a build reads `update-site.json` in its data folder: keys, addresses on `127.0.0.1`, shorter waiting times, and where a version is to break. No other build contains that code. Rust tests cover the rest without an app: `cargo test -p tabula-desktop updates`.

**Before changing schedule, task, exam or reminder logic in `crates/tabula-core`:** run `tools/core-compare` (see its README). It compares the Rust core with the mobile core on random school data and never runs automatically.

**App identifier:** `sk.simondev.tabula.desktop`. The owner must confirm it, **and the product name**, before the first installer: the identifier fixes the data folder, the name the installation folder and the uninstall entry ([specs/UPDATES.md](specs/UPDATES.md) §9).

## Secret scanning (works today)

```sh
gitleaks git --pre-commit --staged --redact --no-banner   # what the hook runs
gitleaks git --redact --no-banner                         # whole history, after commits exist
```

The hook blocks the commit if gitleaks is missing. CI runs `.github/workflows/secrets.yml` on push and pull request once a remote exists. A scanner does not find personal data: review staged files yourself. If a secret is ever committed, **rotate it first**, then clean history.

## Environment files

Copy `.env.example` to `.env` (ignored). Only the Supabase URL and anon key belong there; they are public and protected by row-level security. All other secrets live in Supabase Edge Function secrets or the CI secret store, never in the app or repository. Use separate values per environment ([specs/RELEASE_TEST_MATRIX.md](specs/RELEASE_TEST_MATRIX.md)).

## Troubleshooting

| Problem | Fix |
|---|---|
| "commit blocked: gitleaks is not installed" | `winget install Gitleaks.Gitleaks`, open a new terminal |
| `cargo` or `pnpm` not found after install | open a new terminal; check PATH |
| Linker `link.exe` not found | Visual Studio Installer → "Desktop development with C++" |
| ARM64 build fails to link | add the "C++ ARM64 build tools" component; `rustup target add` |
| Errors from paths with spaces | quote every path |
| Very slow or odd builds in cloud-synced folders | keep the clone and `target/` outside synced folders |
| Feature works in `tauri dev` but not in the built app | check CSP and capabilities ([specs/SECURITY.md](specs/SECURITY.md)) |
| "Tabula Desktop could not start its web view", or a panic with `0x800700AA` / `0x8007139F` | believed, **not proven**: a `msedgewebview2.exe` left by an earlier instance still holds the app's data folder. Wait a moment or end that process (its command line names `sk.simondev.tabula.desktop`). Do not mix starts with and without a WebView debug port. One silent exit seen in review is unexplained |
| Deep link does nothing | Windows dev needs runtime registration; macOS needs the bundled app in `/Applications` |
