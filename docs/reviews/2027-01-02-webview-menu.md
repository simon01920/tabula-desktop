# Review: the filter on the web view's own menu (KI-56)

Reviewed: commit 0cdeb2e on fbdc0cf, branch `feature/webview-menu`. Windows, debug build, Windows in Slovak.

## Verdict: PASS WITH CONDITIONS

The security part holds: no document that a website can put into its frame got an edit menu or an unfiltered one, and a menu that was really opened showed only kept rows. What must change is one row of the list and four sentences: the row for spelling has another name than the code says, and the run that "saw none" could not have seen one.

## Must change before the merge

### C1 (medium). The spelling rows are called `spellcheck`, not `spellCheck`: the code drops them while three documents say they stay

`crates/tabula-print/src/menu.rs:40`. Measured in a title whose `spellcheck` attribute was turned on, with two wrong words: WebView2 put three rows named `spellcheck` (lower case, kind "command", command numbers 41000 to 41002, labels empty) above the edit commands, and the filter removed all three. Microsoft's reference writes `spellCheck`; the installed runtime does not.

The earlier run saw none for a plain reason: the title has `spellcheck="false"` (`NotePage.svelte:231`). So "WebView2 offered no spelling rows for two wrong words" says nothing about WebView2.

**Fix: take `"spellCheck"` out of the list**, do not correct its spelling. Reasons:
- Every row of this kind has the same name, and the labels were empty, so the filter cannot tell a suggestion from "Add to dictionary". The latter would write to a second dictionary (Windows' or the browser's) that the app's Settings neither show nor empty. Whether one of the three was that row could not be told.
- The app has its own spell-check and dictionary (EDITOR §2.2).
- Today nothing changes for the student: the rows are dropped already. A runtime that one day uses the documented name would otherwise switch them on unseen.

Correct with it: the unit test's row list and the comment and filter in `render-check.mjs` ("and the web view's spelling"); SECURITY §4.2 "and spelling rows if WebView2 gives any"; KI-56 "WebView2 offered no spelling rows …"; EDITOR F9 (now VERIFIED: they come, named `spellcheck`).

## Should change, may follow

### S1 (low). Two addresses without an origin count as the same origin

`menu.rs:22`: `origin(page) == origin(frame)` is true for `None == None`, which gives "Field". Not reachable today, because the window's page is always `http://tauri.localhost/…` (`on_navigation`), but it is the one place in the rule that fails open. `origin(page).is_some_and(|own| origin(frame) == Some(own))`, and one test line with two times `about:blank`.

### S2 (low). Three paths end in the unfiltered menu, not in none

- `lib.rs`, `let _ = window.with_webview(…)`: an error is swallowed without a word.
- `filter_menus` is false (a runtime older than `ICoreWebView2_16`, or the registration fails): one line on stderr, which a release build shows nobody.
- `system.rs:116` and `:118`: no event arguments, or the very first `SetHandled(true)` fails.

None can be caused by a website, and nothing better is possible for the third. For the second, `SetAreDefaultContextMenusEnabled(false)` would close it at the price of the fields' menu. Enough for now: SECURITY should say "after an error **while filtering** nothing opens" and name the case that no filter could be set.

### S3 (low). Words marked wrong, and no way to correct them

The notes of a task and of an exam (`TaskDialog.svelte:76`, `ExamDialog.svelte:85`) and every plain `<input>` keep the web view's own check, which is on by default for a `textarea`. Its suggestions are now removed, so a red line there has no remedy, and the browser's check may fetch dictionaries (EDITOR F5) or send text (F10), which the title and the note avoid with `spellcheck="false"`. Simplest: the same attribute for all fields. It is a visible change, so it is the lead's or the owner's to decide.

## 1. The origin test

The address of the page (`PageUri`) and of the clicked frame (`FrameUri`) are cut before the third slash and compared as text, exactly. Microsoft's reference: `FrameUri` is "the uri of the frame", and "will match the PageUri if IsRequestedForMainFrame is TRUE". `webview2-com` passes both through unchanged (`webview2-com-sys` `bindings.rs`). In the run `FrameUri` was always the address of the innermost frame that was clicked, and `IsRequestedForMainFrame` was false everywhere, also for the app's own page: the implementer's claim is right.

Measured with the new part `hostile-menu` and a build that also printed the addresses:

| In the website's frame | What the event reported | Result |
|---|---|---|
| field in `about:blank`, `about:srcdoc`, `srcdoc` with an opaque origin, `blob:`, `data:` | that address; for `blob:` `blob:https://lab.example/…` | nothing opens |
| `data:text/html,http://tauri.localhost/…` | the `data:` address | nothing |
| `https://tauri.localhost.evil.example/` | as written | nothing |
| `http://tauri.localhost/`, a redirect to it, `http://TAURI.localhost:80/` | **`http://tauri.localhost/`, the app's own origin** | nothing |
| `http://tauri.localhost./` | with the dot | nothing |
| `http://tabula-file.localhost/…` | as written | nothing |
| menu key and Shift+F10 in the website | `https://lab.example/lab` | nothing |

The fourth row matters: a website **can** have a frame whose reported address is the app's. What stands there is the browser's error page, because the app's policy has `frame-ancestors 'none'`. It has no field and the website cannot write into it, so the answer is "Other". Even if it had one, the result would be the edit commands. The comment "No website can have the app's origin" should say that this rests on `frame-ancestors 'none'`.

By reading, not run: a name before `@` and punycode stay in front of the third slash and so differ; another port differs; `https:` differs by its scheme. A website is always `https:` (`frame-src https:`), so it cannot even begin with the app's `http://`.

Fail closed: `SetHandled(true)` comes first, and every `?` after it leaves it in force. See S2 for what comes before. Tried in a throw-away build: with an error returned after that line, and the menu otherwise allowed to open, none opened, in the title and in the website.

## 2. The rows

- Kept by `Name`, documented as the **unlocalised** name. Labels were Slovak, names English. Not by place or label. An allow-list: `other`, `moreTools`, `emoji`, `extension` or a new row goes.
- Submenus: only `other` (writing direction) and `moreTools` (Share) were ones; both go whole. None of the kept rows had children or was a submenu. The kind is not checked; if a later runtime made `paste` a submenu, its children would come along. Not worth code today.
- Separators: first, last and double ones cannot occur (test, and seen).
- "Copy" in a website: with a selection that runs across a link the rows were `openLinkInNewWindow`, `saveLinkAs`, `copyLinkLocation`, `copy`, `copyLinkToHighlight`, `print`, `moreTools`, `inspectElement`. Exactly `copy` (command 50150) stays. It copies the selection, as Ctrl+C does; a site can answer the copy with its own text, as with Ctrl+C. `copyLinkLocation`, `copyImage`, `copyImageLocation` go. By SECURITY §4.2 they would be harmless (no window, nothing sent), but nothing asks for them.

## 3. The unsafe code

All eight blocks read against `webview2-com` 0.39.1; each reason given is true.

| Block | Finding |
|---|---|
| `SetHandled` twice | borrowed arguments, cloned to a counted reference by the crate's callback, released at the end |
| `add_ContextMenuRequested` | WebView2 takes its own reference; ours is dropped. Called once, for the one window. Navigation and reload keep the registration. The token is thrown away: it is never removed, which is right |
| target and items | outputs are local variables. If `FrameUri` fails after `PageUri`, one text is not freed: a few bytes on an error, harmless |
| `RemoveValueAtIndex`, `Count`, `GetValueAtIndex`, `Name`/`Kind` | places below the count, from the end; items are dropped; `take_pwstr` frees with `CoTaskMemFree` and accepts null |

- Thread: `with_webview` and the event both run on the thread of the web view.
- Panics: the bodies index nothing that can be outside. The crate's `Invoke` is `extern "system"`, where Rust ends the process instead of unwinding (since 1.81; the project pins 1.101), so no undefined behaviour. The only real panic is `eprintln!` into a closed pipe, in a test copy only.
- Print and PDF share `core()` only.

## 4. The test switch

`told` exists only with `TABULA_WINDOW_AT`, read by `Dev::from_env`, which returns nothing unless `DEV` = `debug_assertions` or the feature `dev-switches` (`state.rs:37`). **Not reachable in a release build.** What is written is the kind of place and the names of the rows; no address, no label, no selected text.

**The open menu was not covered by anything. I tried it**: a throw-away copy of this commit whose handler does the same and then lets the menu open; the rows were read from that window through UI Automation, without touching the desktop.

| Right click | The window that opened |
|---|---|
| title | undo, cut, copy, paste, paste as plain text, select all, in the system's language |
| title, control without the filter | the same, and emoji, writing direction, more tools, inspect |
| selected words of a website | "Copy" alone |
| website without a selection | none within 12 s |

`redo` was handed to WebView2 but appears in neither window, also right after an undo, when it is enabled. So WebView2 leaves it out itself; the filter does not. Documents that promise "redo" in that menu promise a little too much.

Still unverified: a release build, where "Inspect" is absent from the start, and that a chosen row does its work.

## 5. Regressions

Render parts on the reviewed code: `webview-menu`, `menus`, `embeds` and the new `hostile-menu` pass. Print and PDF: the crate's tests are in the workspace run; no print part was started, as only the imports of that code changed.

In the title the menu key and Shift+F10 each asked once and kept the edit commands.

## 6. Documents

They name macOS and the release build as open, which is right. Wrong are the sentences in C1 and, slightly, "after an error nothing opens" (S2).

## Added by this review

`apps/desktop/tests/hostile-menu.mjs` and its two lines in `render-check.mjs`: twelve documents a website can show, none may be taken for the app. `ONLY=hostile-menu node apps/desktop/tests/render-check.mjs`.

## Gates

| Gate | Result |
|---|---|
| `cargo test --workspace` | 711 pass, 19 ignored |
| clippy `-D warnings`, fmt, `check-deps.mjs`, `pnpm lint`, `pnpm check` | clean |
| `node --test apps/desktop/tests/*.test.ts` | 307 pass |
| render check `webview-menu`, `menus`, `embeds`, `hostile-menu` | pass |

Six starts of the app, two of them of the throw-away copy. Its menus stood open for a moment on the test screen; the Escape sent to that window did not close them at once, they were gone before the next step.

**Not checked:** a release build, macOS, choosing a row in the open menu, a web view older than `ICoreWebView2_16`, Windows in another language than Slovak.
