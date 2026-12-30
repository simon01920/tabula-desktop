# QA review: Inter bundled, zoom in a narrow title bar, documents

Date: 2026-12-30. Reviewer: independent Opus QA (wrote none of the reviewed content).

**VERDICT: PASS.** Nothing blocks the commit. Two small wording fixes (N1, N2) and one duty before the first installer (N3).

## 1. Reviewed content

15 uncommitted files on base `c3fb684`, branch `feature/shell`, copied unchanged into a separate folder and built there. SHA-256 over the list (`<blob of the raw bytes>  <path>`, LF): `41ed7e017da78ed1d5d3c3a06f09f8257815d4bbb34573ab61986088f7e3377b`

```
3e357bd1f3bc4b7026b771536ac00e2ad03c89bd  NOTICE
5a8d3e72ad7ffb62af3b146e1b1f54ab5813a212  apps/desktop/src/lib/fonts/InterVariable.woff2
9b2ca37b3ffc77391d8b2ebef4a974ef32bf46ea  apps/desktop/src/lib/fonts/LICENSE.txt
593311405b038db74a4e59dd23745b808275f722  apps/desktop/src/lib/shell/Frame.svelte
80e6edaee6aa23d6ec170f6e5bbfafb878c81671  apps/desktop/src/lib/shell/TitleBar.svelte
bde04cae1f1b1b0d65ba44daa03014979dd09b79  apps/desktop/src/lib/shell/WindowControls.svelte
c81ec6406d95107ba44ecf0b7260d928f301af48  apps/desktop/src/lib/ui/Popover.svelte
c7d8470d3f60090e1bd4fb305f7caf8817293db7  apps/desktop/src/lib/ui/SubjectTile.svelte
de55d2293ee343187bd60a2fabb06c6c29aec0ec  apps/desktop/src/styles/base.css
e1d60c543d2666cdf7f37512d3114a861f168646  apps/desktop/src/styles/tokens.css
e06b796f362f19570a25a1fc31a48b98afdc1e51  apps/desktop/tests/render-check.mjs
fd901763de25452d9613dd1931d14ebda01a4334  docs/DECISIONS.md
ec00099d4e8541afbae5898f311c54e7909a06ae  docs/DESIGN_PROPOSAL.md
8570573a0c6d0c9032f5516ac7addadd761a99a0  docs/DESIGN_SYSTEM.md
30e30d849dfb7bfcc6d7a70dd1790506e688cb38  docs/PROVENANCE.md
```

## 2. The font

| Check | Result |
|---|---|
| Release archive | 33,707,794 bytes, SHA-256 `9883fdd4…6b11e` as stated; size, tag v4.1 and date agree with the project's release page. The page publishes no hash of its own |
| Font file, 352,240 bytes | `693b77d4f32ee9b8bfc995589b5fad5e99adf2832738661f5402f9978429a8e3`. **Genuine:** identical in the archive, in the project's repository at tag v4.1, and on the project's own site |
| Licence file | `262481e8…4935a`, identical in the archive and at tag v4.1 |
| Added to the repository | only these two files; nothing from the archive was run |
| Used in the running app | asked of the browser engine, not of the style sheet: title, sidebar, section labels, numbers, countdown, key cap and buttons all use the embedded file, although Inter is installed on the test computer |
| Network | only the app's own origin and command channel. Content policy unchanged: `font-src 'self'` |
| `@font-face` | weights 100 to 900 in one file, upright. `swap` is right: the file is local |
| Optical size | switched off, so large titles keep the text cut. The title is 292.5 px wide, exactly as in the approved picture. **No title changes shape** |
| Fallback | Segoe UI Variable, Segoe UI, system: sensible |
| Beside the concept, 1440, light and dark | same shapes, weights and positions. The countdown's name is cut one letter earlier, which does not matter |

**The licence (OFL 1.1).** The copyright line names no Reserved Font Name, so condition 3 does not limit us. Even with one, the family name in a style sheet is only a label for the page: the font file is unchanged, still carries its own name, and is no "Modified Version". So "Inter Tabula" is fine. The font is not sold alone, and its licence stands beside it and is named in NOTICE. PROVENANCE has the table's seven cells and is correct.

## 3. Zoom

| Layout width | What the bar shows | Overlap |
|---|---|---|
| 430 | sidebar, countdown, search, reminders, details, window buttons | none |
| 370 | the same without the countdown | none |
| 320 (400 % of the opening window) | the same as at 370 | none |
| 240 (200 % of the smallest window) | sidebar, reminders, details, window buttons | none |
| 120 (400 % of the smallest window) | sidebar, Close | none |

On the real window at 480 × 360 and 400 %, with real mouse and keys: it can be dragged by the middle of the bar and closed. Tab reaches everything on the page and both buttons. Search, back and forward, sidebar and details keep their shortcuts; Windows' own keys minimise and maximise. Only the reminders have no other way at 120 px; one step of zooming out brings them back. Accepted. At this size a small white corner shows where two scroll bars meet: cosmetic.

## 4. Documents

DESIGN_SYSTEM and DESIGN_PROPOSAL §7 agree with the built app on the accessible name, scaling by zoom, Inter, the opening size, the smallest window, and the own title bar with its known limitation. The three new DECISIONS rows (countdown, Supabase, Inter) have four cells, are true to the quoted words, and are public-safe.

- **N1.** DESIGN_SYSTEM §8.20: below 600 "leaving the icon and the minutes". It is the **ring** and the minutes.
- **N2.** DESIGN_SYSTEM §6.2 names only the step at 440. Add the next ones: countdown under 380, search under 280, and under 200 only the sidebar button and Close.
- **N3, before the first installer.** The licences are in the repository, but nothing puts NOTICE or the font's licence into the installed app. OFL condition 2, MIT and ISC ask for them with every copy. Add them to the bundle's resources or show them in About.

## 5. Gates

Frontend passed (26 of 26). Rust for the app passed (37, 1 ignored). Render check passed, with its new checks of the narrow bar and of the loaded font. No built program disappeared.

## 6. Not checked

macOS, the look of scripts Inter does not contain (Japanese, Chinese), screen readers, an installer.
