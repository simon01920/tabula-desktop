# Reuse map: AppFlowy and AFFiNE / BlockSuite

Status: **analysis for M1; used so far as listed in "Taken so far"** (2026-12-30; corrected the same day after the [review](../reviews/2026-12-30-reuse-map.md)). The owner has permitted reuse wherever the licence of the exact path allows it ([../DECISIONS.md](../DECISIONS.md)). An engineering reading of the licence texts, **not legal advice**. Related: [EDITOR.md](EDITOR.md), [../DESIGN_PROPOSAL.md](../DESIGN_PROPOSAL.md), [SHORTCUTS.md](SHORTCUTS.md), [ADR-0004](../adr/0004-shared-core-licensing-boundary.md), [../PROVENANCE.md](../PROVENANCE.md).

**Marks.** **V** = verified: read in the named file. **P** = the file exists at that path, but its behaviour was not read. **W** = verified on 2026-12-30 at the public registry or GitHub, because the checkout does not contain it. **I** = inferred. In a table, the mark covers the whole row unless a cell says otherwise. Routes, efforts, landing places and ranks are recommendations, so they are always **I**.

**Routes.** *Reuse* = copy the file, change names only. *Adapt* = port to Svelte 5 or Tiptap and keep recognisable logic (a derived work, always recorded). *Idea* = write our own from the described behaviour. *No* = do not use. **Effort:** S up to a day, M a few days, L more than a week.

**Path roots.** `BS/` = `blocksuite/affine/` · `FE/` = `packages/frontend/` · `CORE/` = `packages/frontend/core/src/` (all AFFiNE) · `AF/` = `frontend/appflowy_flutter/lib/` · `AFP/` = `AF/plugins/document/presentation/editor_plugins/` · `AFR/` = `frontend/rust-lib/` (all AppFlowy).

**Taken so far (2026-12-30), as recorded in [../PROVENANCE.md](../PROVENANCE.md):** from AFFiNE one adapted file, the resize handle of the sidebar and inspector (`src/lib/shell/ResizeHandle.svelte`, from `resize-panel.tsx`, MIT). Apart from the two projects, the drawings of the Lucide icons (`src/lib/ui/icons.ts`, ISC and MIT). **Nothing else:** no other file of AFFiNE, and none of AppFlowy.

## 1. The short answer

1. **AFFiNE is the useful source.** Its client code and BlockSuite are TypeScript under MIT. It is written for React and Lit, so components are ported, but many small functions are plain TypeScript.
2. **AppFlowy is a source of behaviour, not code.** It is Flutter/Dart under AGPL-3.0. Dart cannot run in our interface; it can only be translated, and a translation is still AGPL and must be recorded.
3. **For the editor, Tiptap stays the base.** Neither project's document table supports merged cells; we need them, and prosemirror-tables has them. What we can take is the interaction layer around the table: handles, add bars, drop position.
4. **The colour and size token files are not in either set of MIT files.** AFFiNE's are a separate MPL-2.0 package. We keep Tabula's own tokens.
5. **Nothing from either project goes into `tabula-core` or `tabula-page`**, whatever its licence (ADR-0004, decision 2).

## 2. Exact revisions

| Project | Version | Commit | How established |
|---|---|---|---|
| AFFiNE (branch archive `canary`) | 0.27.5 (`package.json`, V) | `216fe12f27018d6eb1b35776bf8a5cb0d03cadb6`, 2026-12-29 | GitHub writes the commit into the comment of the ZIP archive (V); the commit exists upstream (W) |
| AppFlowy (branch archive `main`) | 0.11.4 (`pubspec.yaml`, `CHANGELOG.md`, V) | `8fcee27d9bd93aad4ee0191d5d8d915d6a9a4e93`, 2026-10-28 | same (V, W) |

Every file in both checkouts was compared with its archive by CRC: 10,391 and 4,597 files, **no difference and none missing** (V). The code can therefore be taken from the checkouts and cited with these commits; no new download is needed. The checkouts hold no Git data, so **keep both archives**: only they prove the revisions. SHA-256: `AFFiNE-canary.zip` `f3d372ba9a4b4b29689d834015f6293edbae3dbdb3f4d91e5f360447359e7baa`, `AppFlowy-main.zip` `b9dcd4d0b5234148231a91c7073911f706c511b2fc0d995042234b88246e8a0e` (V).

**Not in the checkouts.** AppFlowy's editor engine is a separate package, `AppFlowy-IO/appflowy-editor` at `470c4e7`, and its plugins are `AppFlowy-plugins` at `4efcff7` (V, `pubspec.yaml`). So the base slash-menu popup, selection and text input are **not** in our copy. Its Rust document model is `AppFlowy-Collab` at `4dfccef` (V, `AFR/Cargo.toml`).

## 3. Licences, path by path

### 3.1 AFFiNE

| Path | Licence that applies | Evidence |
|---|---|---|
| Everything not listed below, including `packages/frontend/**`, other `packages/common/**` and `blocksuite/**` | **MIT**, "Copyright (c) 2022-present TOEVERYTHING PTE. LTD. and its affiliates." | root `LICENSE` and `LICENSE-MIT`; root `package.json` says MIT; 75 `package.json` files say MIT, among them `BS/shared`, `BS/components`, `BS/widgets/slash-menu`, `BS/blocks/table` (V). `FE/core`, `FE/component`, `FE/i18n` and `packages/common/infra` have no licence field, so the root text applies (V) |
| `packages/backend/**`, `packages/common/native/**` | **AFFiNE Enterprise Edition licence**: production use needs a paid subscription; copying and distributing are forbidden | root `LICENSE`; `packages/backend/server/LICENSE`, `packages/backend/native/LICENSE`, `packages/common/native/LICENSE` (V) |
| `blocksuite/docs`, `blocksuite/docs-site` | **MPL-2.0** by their `package.json`, which is stricter than the root text | V |
| `packages/common/theme` | empty: "moved to toeverything/design" | V |
| Third-party parts inside MIT folders | their own licences | for example `BS/blocks/surface/src/utils/rough/LICENSE`, `blocksuite/framework/global/src/gfx/perfect-freehand/LICENSE`, the MIT header of `BS/shared/src/adapters/markdown/gfm.ts` (V) |

**The contradiction in the licence files is real.** The Enterprise text ends with a sentence saying that any part "distributed as part of AFFiNE CE or … served client-side as … JavaScript" is under MPL-2.0 (V). It names the Community Edition and client-side files in general, not only its own two folders. The root `LICENSE`, `LICENSE-MIT`, the README ("free for self-hosting under the MIT license") and 75 package files say MIT (V).

**MIT is the better reading (I):** the root file assigns licences by folder and sends readers to the Enterprise text for two folders only; every BlockSuite package we would use says MIT itself; no file we would use has an MPL header. `FE/core` and `FE/component` have no licence field, so the shell rows rest on the root file alone.

**Safe under both readings (I):**

- Adapted AFFiNE code stays in **its own files**, with the header of §10, and the files are published. MIT asks for the notice.
- If the MPL reading were right, **our changes to such a file would have to be offered under MPL-2.0 too**; section 3.3 of the MPL allows the AGPL in addition, not instead. So the header offers our changes under either licence, and `NOTICE` names the MPL and where its text is. The price: these files, and only these, are also available under the MPL.
- No "Incompatible With Secondary Licenses" notice exists in the checkout (V).

Reuse is permitted by the owner (2026-12-30) and [PROVENANCE.md](../PROVENANCE.md) says so. One sentence of confirmation from the publisher would still be worth asking for; it is not a condition.

### 3.2 AppFlowy

| Path | Licence | Evidence |
|---|---|---|
| Whole repository | **AGPL-3.0** | root `LICENSE`; README "Distributed under the AGPLv3 License" (V). No "or any later version" statement was found (V) |
| `appflowy_flutter/packages/*` (`appflowy_ui`, `flowy_infra`, `flowy_infra_ui`, `appflowy_popover` …) | their `LICENSE` files contain only "TODO: Add your license here." (V) | treated as AGPL-3.0 through the root file (I) |
| `AF/shared/popup_menu/appflowy_popup_menu.dart`, `AF/flutter/af_dropdown_menu.dart` | the first says it is copied from the Flutter source; both carry other people's copyright lines (V) | not needed |
| `appflowy-editor` (separate) | dual: AGPL-3.0 **and** MPL-2.0, the user may choose | its `LICENSE` at `470c4e7` (W) |
| `AppFlowy-Collab` (separate) | AGPL-3.0 | W |

**What the AGPL means for us.**

- The app (`apps/desktop`, `tabula-notes`, `tabula-store`, `tabula-sync`) is AGPL-3.0 too, so AppFlowy code is **compatible there** (I). Duties: keep the notices, state that and when we changed the file, publish the complete source of each release. The public repository and the About link already serve the last one.
- It can **never** enter `tabula-core` or `tabula-page`, not even one function, not even translated.
- We could never relicense such a file. Everything taken from AppFlowy narrows the owner's choice LC-2 (making `tabula-notes` permissive for mobile). **Therefore: take nothing from AppFlowy into `tabula-notes`.**
- **Dart and Flutter code cannot be reused directly**, only translated.

**When is a translation still a derived work?** (I)

| Situation | Result |
|---|---|
| Rewriting a Dart or Rust function line by line, or following its structure, order of cases, names or comments | **Derived work: AGPL-3.0, recorded in PROVENANCE, never in the core** |
| Copying tables of values, texts, icons or test files | Copying; recorded |
| Reading the code, writing down the behaviour in plain words ("a deep breadcrumb shows the first part and the last two"), then writing our own code from that sentence | Idea only; listed under "Studied references" |
| In doubt | Record it as adapted |

The same test applies to AFFiNE code; there the only consequence is a notice.

### 3.3 Obligations in one table

| Source licence | What we must do |
|---|---|
| MIT (AFFiNE, BlockSuite) | Keep the copyright line and the full MIT text with every copy: header in the file, full text in `NOTICE`, and `NOTICE` shipped in the installed app and shown from About |
| AGPL-3.0 (AppFlowy) | As above, plus: mark the file as changed with a date, keep it AGPL-3.0, publish the corresponding source |
| MPL-2.0 (`@toeverything/theme`; AFFiNE client code only if the second reading of §3.1 applied) | Changed MPL files stay available under MPL-2.0, in source form, with the licence named; the AGPL may be offered in addition. For AFFiNE code the header and the `NOTICE` sentence of §10 do this |
| Apache-2.0 (Atlassian drag and drop) | Ship the licence text and any `NOTICE`, and the notices of the three small packages it brings along; compatible with AGPL-3.0 in this direction only |

### 3.4 Code snippets of unclear origin inside MIT files

Do **not** copy these, although the file around them is MIT. All V for the file, I for the conclusion.

| File | Why |
|---|---|
| `BS/components/src/hover/middlewares/safe-area.ts` | the line-intersection helper points to a Stack Overflow answer (CC BY-SA terms); the rest is ported from Floating UI. If we need a "safe triangle", take it from Floating UI itself (MIT) |
| `BS/blocks/latex/src/adapters/markdown/preprocessor.ts` | refers to a comment in another project's issue tracker as its source |
| `BS/shared/src/utils/number-prefix.ts` | the Roman-numeral function is "derived" from a GitHub gist without a stated licence |
| `BS/shared/src/utils/dnd/calc-drop-target.ts` | the visibility test points to a Stack Overflow answer; the file is "Idea" only and must not become "Adapt" |

More links of this kind exist, for example in `BS/components/src/{portal/helper.ts,hover/when-hover.ts,toast/html-to-element.ts}`, `BS/blocks/surface/src/utils/index.ts` and `FE/component/src/ui/toast/toast.ts` (V, searched). **Rule: before adapting any file, search it for `stackoverflow`, `gist` and "copied/ported/derived from".**

## 4. Top fifteen for M1, ranked by value, and four additions

| # | Take | From | Licence | Route | Effort | Lands in |
|---|---|---|---|---|---|---|
| 1 | Slash menu: grouping, conditions, ranking, keyboard and closing rules | `BS/widgets/slash-menu/src/{utils,types,slash-menu-popover}.ts`, `BS/shared/src/utils/string.ts` | MIT | Adapt on `@tiptap/suggestion` | M | `src/lib/editor/slash/` |
| 2 | Table handles, add bars, "drag to add" | `BS/blocks/table/src/{add-button,table-cell}.ts` and their CSS files | MIT | Adapt on prosemirror-tables | M to L | `src/lib/editor/table/` |
| 3 | Drop position when a row or column is dragged | `BS/shared/src/utils/drag-helper/linear-move.ts` | MIT | **Reuse** | S | `src/lib/editor/table/` |
| 4 | Sidebar tree: row structure, hover actions, auto-expand, drop rules | `CORE/desktop/components/navigation-panel/tree/{node.tsx,node.css.ts}` | MIT | Adapt | M to L | `src/lib/shell/tree/` |
| 5 | Sidebar and inspector: resize, collapse, floating overlay | `FE/component/src/components/resize-panel/resize-panel.tsx`, `CORE/modules/app-sidebar/` | MIT | Adapt | S to M | `src/lib/shell/` |
| 6 | Tree drop zones (above, below, inside, outdent) | packages `@atlaskit/pragmatic-drag-and-drop` 4.0.2 and `-hitbox` 3.0.1 (current, W); AFFiNE uses version 2 | Apache-2.0 | Dependency | S | `package.json` |
| 7 | Block handle: appearance, position on the first line, click selects | `BS/widgets/drag-handle/src/{styles,config}.ts`, `watchers/pointer-event-watcher.ts` | MIT | Adapt on `@tiptap/extension-drag-handle` | M | `src/lib/editor/handle/` |
| 8 | Link checks and splitting pasted text at addresses, with tests | `BS/shared/src/utils/url.ts`, `BS/shared/src/__tests__/utils/url.unit.spec.ts` | MIT | Adapt (tighten) | S | `src/lib/editor/link/` |
| 9 | Command palette: several sources, groups, stable selection | `CORE/modules/quicksearch/{entities/quick-search.ts,views/cmdk.tsx,views/cmdk.css.ts}` | MIT | Adapt | M | `src/lib/shell/palette/` |
| 10 | Paste clean-up for Google Docs and mixed `div` content; order of formats | `BS/shared/src/adapters/html/rehype-plugins/*.ts`, `BS/foundation/src/clipboard.ts` | MIT | Adapt to `transformPastedHTML` | S | `src/lib/editor/paste/` |
| 11 | Markdown and HTML test cases | `BS/all/src/__tests__/adapters/{markdown,html}.unit.spec.ts` | MIT | Adapt (inputs only) | M | `src/lib/editor/**/*.test.ts` |
| 12 | Selecting blocks with a drawn rectangle | `BS/widgets/page-dragging-area/src/{index,utils}.ts`, `BS/shared/src/utils/auto-scroll.ts` | MIT | Adapt (`auto-scroll.ts`: reuse) | M to L | `src/lib/editor/selection/` |
| 13 | Settings page layout: rows, headers, section list | `FE/component/src/components/setting-components/`, `CORE/desktop/dialogs/setting/` | MIT | Adapt | S | `src/lib/shell/settings/` |
| 14 | Breadcrumb shortening and title bar rules | `AF/workspace/presentation/widgets/view_title_bar.dart` | AGPL-3.0 | Idea | S | `src/lib/shell/` |
| 15 | Table menu contents: what is offered and when it is hidden | `AFP/simple_table/simple_table_more_action.dart` | AGPL-3.0 | Idea | S | `src/lib/editor/table/` |

**Added after the review.** Row 16 ranks beside row 4: it is the owner's "list of pages with dates" and "cards or list".

| # | Take | From | Licence | Route | Effort | Lands in |
|---|---|---|---|---|---|---|
| 16 | Page explorer: cards or list, sorting, grouping, shown columns, dates | `CORE/components/explorer/{types.ts,display-preference.ts,display-menu/,docs-view/}` | MIT | Adapt; date columns: Idea | M | `src/lib/shell/pages/` |
| 17 | Right panel with several tabs | `CORE/modules/workbench/view/sidebar/`, `CORE/desktop/pages/workspace/detail-page/tabs/` | MIT | Adapt | S to M | `src/lib/shell/inspector/` |
| 18 | Outline in that panel | `BS/fragments/outline/src/`, above all `utils/scroll.ts` | MIT | Idea | S to M | `src/lib/editor/outline/` |
| 19 | Calendar and week picker | `FE/component/src/ui/date-picker/` | MIT | Idea; compare `bits-ui` first | M | `src/lib/shell/date/` |

Why four efforts are ranges: **2** merged cells, keyboard access and one undo step are new work; **4** the source has no keyboard use and no roles; **5** three modes, separator keys, reduced motion; **12** the rules are tied to BlockSuite's components, little remains beyond the rectangle tests.

**Style files** (rows 2, 4, 5, 9, 13, 16, 17) take their colours from the MPL-2.0 theme package. Replace every such reference by a Tabula token; do not copy the values.

`src/lib/…` means `apps/desktop/src/lib/…`.

**Fix before any drag work starts (rows 4, 6, 7).** Tauri replaces WebView2's drag-and-drop handler. Its documentation says `dragDropEnabled` (default `true`) must be disabled to use HTML5 drag and drop **on Windows** (W). Our `tauri.conf.json` does not set it, and the window is built from that configuration (V). The Tiptap drag handle and the Atlassian package both use HTML5 dragging, so they are expected to fail there (I, not run). Set `"dragDropEnabled": false`. Files dropped on the page then arrive as contents without a path (I): take them through `@tiptap/extension-file-handler`. The documentation speaks only about Windows and reports about macOS disagree, so **test dragging and file drop on macOS as well**.

## 5. Workspace shell

### 5.1 Where things are

| Part | AFFiNE (MIT, React) | AppFlowy (AGPL-3.0, Dart) | For us |
|---|---|---|---|
| Sidebar frame | V `CORE/modules/app-sidebar/views/index.tsx`, `entities/app-sidebar.ts` | P `AF/workspace/presentation/home/menu/sidebar/sidebar.dart` | Adapt AFFiNE, S |
| Tree row and nesting | V `CORE/desktop/components/navigation-panel/tree/node.tsx` | P `AF/workspace/presentation/home/menu/view/view_item.dart` | Adapt AFFiNE, M |
| Folders and spaces | V `CORE/modules/organize/{entities/folder-node.ts,stores/folder.ts}` | P `AF/workspace/application/sidebar/space/space_bloc.dart` | Idea: our tree is subjects and pages, stored in Rust |
| Drag to reorder | V `node.tsx`, `FE/component/src/ui/dnd/drop-target.ts` | V `AF/workspace/presentation/home/menu/view/draggable_view_item.dart` | §5.3 |
| Favourites | V `CORE/modules/favorite/stores/favorite.ts`; P `navigation-panel/sections/favorites/` | P `AF/workspace/application/favorite/` | Idea |
| Recents | V `CORE/modules/quicksearch/services/recent-pages.ts` | V `AF/workspace/application/recent/cached_recent_service.dart` | Idea |
| Trash | P `CORE/desktop/pages/workspace/trash-page.tsx`, `CORE/components/root-app-sidebar/trash-button.tsx` | P `AF/plugins/trash/` | Idea: ours is a filter in All pages |
| Remembering which groups are open | V `CORE/modules/navigation-panel/services/navigation-panel.ts` | — | Idea, S |
| Page title | V `BS/fragments/doc-title/src/doc-title.ts` | P `AFP/header/cover_title.dart` | Adapt behaviour, S |
| Page icon | V `CORE/blocksuite/block-suite-editor/doc-icon-picker.tsx` | P `AFP/header/emoji_icon_widget.dart` | Idea: subjects already have an emoji |
| Cover | none found for pages (I) | P `AFP/cover/`, `AFP/header/desktop_cover.dart` | Own code. The approved design has covers of its own: a frame in the subject's colour around a page preview, and an optional picture on a subject's page ([DESIGN_SYSTEM §4](../DESIGN_SYSTEM.md#4-subject-identity)). Nothing is taken from AppFlowy |
| Breadcrumb | only on collection and tag pages: P `CORE/desktop/pages/workspace/{collection,tag}/list-header.tsx` | V `AF/workspace/presentation/widgets/view_title_bar.dart` | Idea from AppFlowy, S |
| Back and forward | V `CORE/modules/navigation/entities/navigator.ts` | P `AF/workspace/presentation/home/navigation.dart` | Own code on SvelteKit's router |
| Tabs, split view | P `CORE/modules/app-tabs-header/`, `CORE/modules/workbench/view/split-view/` | V (first part) `AF/workspace/application/tabs/tabs_bloc.dart` | No: not in v1 |
| Page list, cards or list | V `CORE/components/explorer/` | not studied | Adapt, M: §5.8 |
| Right-hand panel | V `CORE/modules/workbench/view/{workbench-root.tsx,sidebar/sidebar-container.tsx}` | — | Adapt: same frame as the sidebar, mirrored; tabs in §5.9 |
| Command palette | V `CORE/modules/quicksearch/` | P `AF/workspace/presentation/command_palette/` | Adapt AFFiNE, M |
| Settings | V `CORE/desktop/dialogs/setting/`, `FE/component/src/components/setting-components/` | P `AF/workspace/presentation/settings/shared/` | Adapt AFFiNE, S |
| Header on a narrow window | V `CORE/desktop/pages/workspace/detail-page/use-header-responsive.ts`: actions disappear at 500, 400 and 300 px of **available** width | — | Idea: measure the header, not the window |
| Find in page | V `CORE/modules/find-in-page/entities/find-in-page.ts` calls Electron | — | No: use Tiptap's extension |

### 5.2 Collapse, resize and floating behaviour (AFFiNE)

All V in `resize-panel.tsx`, `resize-panel.css.ts` and `app-sidebar/`:

- Four states: open, closed, floating (pointer near the edge while closed), floating with a dimmed background (small screens).
- The handle is 8 px wide with a 2 px line, 4 px while dragging. **A click without movement closes the panel**; a drag changes the width between a minimum and a maximum.
- Opening moves a margin for 300 ms; the animation is off while dragging. The content does not change width during it (`contain: strict`).
- A closed panel becomes `visibility: hidden`, so its controls cannot take focus.
- A floating sidebar closes 20 px beyond its edge, but not while a menu is open.

Adaptation notes (I): use pointer events with pointer capture instead of `mousemove` on the document; add what is missing for the keyboard (`role="separator"`, `aria-valuenow`, arrow keys); respect reduced motion; keep our widths from [DESIGN_SYSTEM §6](../DESIGN_SYSTEM.md#6-layout). The `hovering` state is optional; leave it out of the first version.

### 5.3 The tree and dragging

| Rule | Source | Use |
|---|---|---|
| Three targets on a row: above, below, inside; plus outdent at the end of a group | V `node.tsx`; the geometry itself is in the Atlassian package (`tree-item`) | dependency at its current version, following its own documentation, not AFFiNE's calls for version 2; `tree-item` still exists in `-hitbox` 3.0.1 (W) |
| 20 px of indent per level | V `node.tsx` | value, own choice |
| A closed row opens after 1 second of hovering with "inside" | V `node.tsx` | adapt |
| After dropping inside, the target opens | V `node.tsx` | adapt |
| Dropping on itself does nothing | V `node.tsx` | adapt |
| A page cannot be moved into its own descendant; a broken parent chain is detected as a loop | V `CORE/modules/organize/stores/folder.ts` (`isAncestor`); V `draggable_view_item.dart` (`containsView`) | rule for our Rust store, written new |
| The line "above" is only offered on the first row; elsewhere "below the previous" is the same place | V `draggable_view_item.dart` | idea |
| Order between two neighbours is a fractional key; a random ending keeps keys made on two devices apart | V `BS/shared/src/utils/fractional-indexing.ts` over the package `fractional-indexing` (CC0-1.0, W) | our `sortKey` already is a fractional index with ties broken by `id`. **Check:** with two equal keys there is no key "between" them, so the store must first give one of them a new key |

**Accessibility gap.** No `role` or `aria-` attribute was found in AFFiNE's navigation panel, slash menu, table or resize panel; the only one in the drag-handle package labels its "+" button (V, searched). So we take the pointer behaviour and add ourselves: `role="tree"`/`treeitem` with levels, arrow keys, F2 rename, and "Move to…" as the alternative to dragging.

### 5.4 Command palette (AFFiNE)

- V: sources are independent; each receives the query and returns items with a group, score, shortcut and time; the palette joins them, sorts and shows loading per source (`entities/quick-search.ts`, `types/item.ts`, `impls/*.ts`).
- V: sizes: input row 66 px, item at least 44 px, list up to 400 px, list height animated in 0.1 s (`views/cmdk.css.ts`).
- V: three recent pages are remembered (`services/recent-pages.ts`). We should store more and show about five (I).
- V: selection rule in `views/cmdk.tsx`: typing selects the first item; when late results arrive, a selection the user moved is kept. **Do not copy the reducer as it stands:** its last case writes to `selectedExists` instead of `selectedValue`, and it looks for the old selection in the old list.
- **No** to `utils/highlighter.ts`: it builds a marked-up string from page text; our Rust search already returns safe segments (`Segment.ts`, V).
- Accent-insensitive search is not covered by their matching functions (V); ours must find "úlohy" for "ulohy".
- Their list comes from `cmdk` (React). For Svelte, use a plain list with `aria-activedescendant`, or a headless library such as `bits-ui` (MIT, Svelte 5, W) if the implementer needs more than the palette from it.

### 5.5 Sizes and tokens

Measurements for comparison with our own proposal; numbers alone need no notice, a copied style file does (I).

| Item | AFFiNE (V) | AppFlowy (V, `AF/workspace/presentation/home/home_sizes.dart`, `appflowy_ui/lib/src/theme/data/shared.dart`, `simple_table_constants.dart`) |
|---|---|---|
| Sidebar width | 248 default and minimum, 480 maximum | 268 minimum |
| Right panel | 320 to 1400; floats below 768 px window width | 380 (notifications) |
| Tree row | 30 minimum height, 4 radius, 6 side padding, 20 icon | 30 height, 16 left padding |
| Group heading | 20 height, extra-small text, weight 500 | — |
| Top bar | 52 | 44; tab bar 40 |
| Menu | 180 minimum width, 8 radius, 8 padding; item 22 line height, 4 padding | — |
| Slash menu | 280 wide, 390 maximum height, 44 per item, 28 icon box | in the separate editor package |
| Floating toolbar | 36 high, 8 gap | 40 high |
| Table | column 120 default, 60 minimum; row 39 | column 160 default, 36 minimum; row 36; resize handle 3 |
| Spacing scale | no named scale found | 4, 6, 8, 12, 16, 20 |
| Radius scale | no named scale found | 4, 6, 8, 12, 16, 20 |
| Editor text width | 944 (W, theme package) | — |

**Can the token files be reused?**

| Candidate | Licence | Route |
|---|---|---|
| `@toeverything/theme` 1.1.23 (`style.css`, 639 CSS variables; used by AFFiNE as `cssVar` and `cssVarV2`) | **MPL-2.0** by the `LICENSE` in the package; its `package.json` has no licence field (W) | **No.** Legally possible as separate files, but they are AFFiNE's brand colours, and most variables serve parts we do not have |
| `frontend/appflowy_flutter/packages/appflowy_ui/script/*.tokens.json` (primitive values, then "semantic" names for text, icon, border, fill in light and dark) | AGPL-3.0 through the root (V, I) | **Idea:** the two-layer structure, primitive then semantic, is worth following with our own names and values. Do not copy the files |
| `FE/component/src/theme/global.css` | MIT (V) | No: a general reset; ours exists |

### 5.6 Settings and title

- V: AFFiNE's settings window is at most 1280 × 920, with a section list of 25 % (maximum 242 px) and a content column of at most 560 px; a row has name and description left, control right. Ours is a page, not a dialog; the row and header pattern fits unchanged.
- V: title behaviour in `doc-title.ts`: Enter splits the title at the caret and moves the rest into a new first paragraph; ArrowDown goes to the first text block; Tab is swallowed; nothing happens during IME composition. Adapt with one change: **never create a paragraph just by moving the caret** (their ArrowDown does when the note is empty; our H2 forbids it), and let Tab move the focus.

### 5.7 Breadcrumb (AppFlowy, idea)

Behaviour in our own words, to be implemented without the source open: the workspace itself is not shown; a deep path shows the first part (for us the subject) and the last two, with "…" between them; only the last part can be renamed in place; a deleted page shows "Trash" as its parent (V, `view_title_bar.dart`). Improvement for us: "…" opens a menu with the hidden parts.

### 5.8 Page explorer (AFFiNE): list or cards, sorting, grouping, dates

Paths under `CORE/components/explorer/`; all V, MIT by the root file.

| Part | Behaviour | Route for us |
|---|---|---|
| `types.ts`, `display-preference.ts` | **one settings record** (view, sort, group, shown columns, icon, preview) drives every view. Each view keeps its own record, saved on the device, over defaults: newest change first; the list grouped by change date, the cards not grouped | Adapt with three layouts (grid, preview cards, list), one record per place (all pages, subject) |
| `display-menu/view-toggle.tsx` | three small icons as a radio group: masonry, grid, list | Adapt with all three, as approved ([DESIGN_SYSTEM §8.9](../DESIGN_SYSTEM.md#89-view-tabs-and-the-three-way-view-switch)); add names for screen readers |
| `display-menu/order.tsx` | choosing the active field again reverses the direction; an arrow shows it | Adapt |
| `docs-view/docs-list.tsx` | list row 42 px, group header 24 px, cards at least 220 px wide and stretched, gaps 12 (list) and 24 (cards), only visible items are drawn; Esc leaves selection mode | Adapt the sizes and layout; CSS grid first, drawing only visible rows when a measurement asks for it |
| `docs-view/doc-list-item.tsx` | title with a preview line; Shift+click starts selecting, a second Shift+click takes the range | Adapt; add keyboard selection |
| `docs-view/properties.tsx`, `doc-list-item.css.ts` | created, then updated, in a fixed order; column groups disappear when the **row** is narrower than 750 and 560 px (container query) | Idea, S: change date stays longest |
| `CORE/modules/collection-rules/impls/{group-by,order-by}/updated-at.ts` | a page **without a change date is dropped** from the result; one group per calendar day, in the computer's own zone | **Do not copy.** Sort and group in Rust with an explicit zone, never drop a page, group as Today, Yesterday, This week, then months |

### 5.9 Right panel with tabs, outline, page details

- V `CORE/modules/workbench/view/sidebar/{sidebar-container,sidebar-header-switcher}.tsx`: icon tabs of 24 px in the panel's header; each page view offers its own tabs and remembers the active one; hidden tabs stay mounted. P `detail-page/tabs/`: outline, journal with calendar, chat, frames, analytics. **Adapt** for lesson, tasks, outline and backlinks, with `role="tablist"` and arrow keys. Mount a tab only when it is first opened (I).
- V `BS/fragments/outline/src/utils/scroll.ts`: the active heading is the last one above the middle of the visible area; a click scrolls smoothly, waits until the block stands still, then marks it for one second. **Idea:** headings come from ProseMirror; no smooth scrolling under reduced motion; recompute at most once per frame (theirs runs on every scroll event). P `outline-panel-body.ts`.
- V (first part) `FE/component/src/ui/property/property.tsx`: name and value rows in a foldable section with "show all". **Idea** for page details under the title.
- Covers: AppFlowy has them (P `AFP/header/{document_cover_widget,desktop_cover}.dart`, AGPL-3.0). The owner approved covers on 2026-12-30 in our own form ([DESIGN_SYSTEM §4](../DESIGN_SYSTEM.md#4-subject-identity)); AppFlowy's code is not needed for it.

### 5.10 Date picker (AFFiNE)

V `FE/component/src/ui/date-picker/calendar/{day-picker,types}.tsx`; P `week-date-picker.tsx`. Month grid with 28 px cells, choice of month and year from the title, a "Today" button, one focusable day, arrows move by day and week. **Idea:** cells are clickable `div`s without grid roles, weekday names start on Sunday by default, and it depends on `dayjs`. Ours needs the student's first day of the week, lesson days marked, targets of at least 24 px, Page Up/Down. Compare the calendar of `bits-ui` (MIT, Svelte 5) before writing one.

## 6. Editor

### 6.1 What Tiptap already gives us, and what is left to take

Package facts are W (3.35.3, all MIT).

| Need | Exists in Tiptap or ProseMirror | Left for us | Best source |
|---|---|---|---|
| Slash trigger, query, dismissal | `@tiptap/suggestion` | list, groups, ranking, look | BlockSuite, adapt |
| Block handle | `@tiptap/extension-drag-handle`, with nested blocks and a lock | "+" button, menu, look, click to select | BlockSuite, adapt |
| Selecting whole blocks | `@tiptap/extension-node-range` | drawn rectangle, keys | BlockSuite, adapt |
| Table model, merge, split, resize, move row or column | prosemirror-tables 1.8.5 (`mergeCells`, `splitCell`, `moveTableRow`, `moveTableColumn`, `columnResizing`, `CellSelection`, `TableMap`) | handles, add bars, menus, equal widths, colours | BlockSuite, adapt |
| Toggle, to-do, code, maths, files, Markdown | `extension-details`, list package, `code-block-lowlight`, `extension-mathematics`, `extension-file-handler`, `@tiptap/markdown` | look and small key rules | ideas |
| Callout | nothing | node, keys, look | ideas |

### 6.2 Framework-independent logic versus framework-bound code

| Can be lifted or ported with little change (plain TypeScript, V) | Tied to a framework or to BlockSuite's own document model (V) |
|---|---|
| `drag-helper/linear-move.ts`, `drag-helper/cell-select.ts` (all under `BS/shared/src/utils/`) | every class that extends `LitElement`, `WidgetComponent`, `ShadowlessElement`: slash popover, drag-handle widget, toolbar widget, table cell |
| `auto-scroll.ts`, `string.ts`, `url.ts` | everything using `BlockStdScope`, `BlockModel`, `Store`, `inlineEditor` (their text engine, not ProseMirror) |
| rectangle tests in `page-dragging-area/src/utils.ts` | `drag-event-watcher.ts` (1,742 lines, mostly for their canvas and data model) |
| `buildSlashMenuItems`, `parseGroup` in `slash-menu/src/utils.ts` (remove their context type) | `table-data-manager.ts`: keyed rows and columns, no spans |
| the tree changes in `rehype-plugins/*.ts` (they need a `rehype` tree; port to DOM nodes) | all adapters that produce BlockSuite snapshots, `paste.ts` |
| AFFiNE's `resize-panel` mouse logic | AFFiNE React components, `vanilla-extract` styles (translate to CSS by hand) |
| — | all AppFlowy interface code (Flutter widgets) |

### 6.3 Candidates

| Candidate | Path | What it does | Licence | Route, reason | Effort |
|---|---|---|---|---|---|
| Slash list builder | V `BS/widgets/slash-menu/src/utils.ts` | items carry `group: "4_Media@0"` (order, name, position), a `when` condition and search aliases; one function filters, sorts, nests | MIT | **Adapt**; use a typed `{group, order}` object instead of the string code. Aliases per language | S |
| Slash filter and ranking | V `BS/shared/src/utils/string.ts`, `slash-menu-popover.ts` | letters in order match ("fuzzy"), then rank by longest common part; submenus are searched too; group names hide while searching | MIT | **Adapt**, with three changes: remove accents from both sides; **rank by the best score of the name and all aliases** (theirs filters by aliases but ranks by the name only, so an item found through a Slovak alias would sort last); put exact starts first | S |
| Slash keys and closing | V `slash-menu-popover.ts` | ↑ ↓ wrap around, Tab and Shift+Tab move, → ← submenus, Enter; Esc, Space, or deleting past the start closes; no result hides the list but lets the user continue; typed text is removed **before** the command runs; IME handled apart | MIT | **Adapt**; drop Ctrl/Cmd+N and +P as list keys, they are New page and Print in [SHORTCUTS.md](SHORTCUTS.md) | M |
| Slash in tables | V `AFP/slash_menu/slash_menu_items_builder.dart` | a separate shorter list inside tables | AGPL-3.0 | **Idea**: our rule already exists in EDITOR §5.3 | S |
| Handle look and position | V `BS/widgets/drag-handle/src/{styles,config}.ts`, `components/add-block-widget.ts` | six dots in 14 × 26 px, "+" of 16 px beside it, both aligned to the first line; hidden in print | MIT | **Adapt**; targets must be at least 24 × 24 px for us | S |
| Handle behaviour | V `watchers/pointer-event-watcher.ts` | click selects the block, second click clears; stays with a multi-block selection; skipped while a button is down, dragging or read-only; pointer moves limited to one per frame | MIT | **Adapt** as a small layer over the Tiptap extension | M |
| Drop target rules | V `BS/shared/src/utils/dnd/calc-drop-target.ts` | before, after, inside a list item (24 px further right); a drop next to itself is ignored; line drawn in the middle of the gap | MIT | **Idea**: ProseMirror's own drop cursor comes first; use these rules if it proves unclear in lists and toggles | M |
| Block menu | V `AFP/actions/option/option_actions.dart` | delete, duplicate, turn into, move up/down, copy link, colour, align; turn-into only for text-like blocks | AGPL-3.0 | **Idea**: matches our list | S |
| Creating columns by dropping at the side | V `AFP/actions/drag_to_reorder/util.dart` | side-by-side blocks | AGPL-3.0 | **No**: no column block in our schema | — |
| Block selection by rectangle | V `BS/widgets/page-dragging-area/src/{index,utils}.ts` | drag from the margin; picks children when the rectangle lies inside one parent, otherwise top-level blocks; scrolls at the edges | MIT | **Adapt**; map to a node range. Only the rectangle tests can be lifted | M to L |
| Edge scrolling | V `BS/shared/src/utils/auto-scroll.ts` | 50 px zone, speed by distance | MIT | **Reuse** | S |
| Collapsed headings and selection | V `BS/blocks/root/src/keyboard/keyboard-manager.ts` | deleting a collapsed heading deletes its hidden content too | MIT | **Idea**: for our toggles, make the hidden part visible to the user before deleting it | S |
| Toolbar actions | V `BS/widgets/toolbar/src/utils.ts` (`combine`), `BS/blocks/root/src/configs/toolbar.ts` | a list of actions with `when`, `active`, `run`, placement and score, merged by id | MIT | **Idea**: our fixed toolbar needs one plain table of commands with `isEnabled` | S |
| Floating bar position | V `autoUpdatePosition` in the same file | Floating UI with `inline`, `shift`, `flip`, `hide` | MIT | **Idea**: use `@floating-ui/dom` (MIT, W) for the table bar and link popover | S |
| Link popover | V (keys and layout), rest P: `BS/inlines/link/src/link-node/link-popup/{link-popup,styles}.ts` | create and edit with address and text; Enter confirms, Esc closes, not during IME; 320 px wide | MIT | **Adapt** the flow; markup new | S |
| Address checks | V `BS/shared/src/utils/url.ts` | allowed schemes, adds `https://`, splits pasted text into text and links, strips brackets and punctuation around them | MIT | **Adapt**: allow only `http`, `https`, `mailto`, `tel`; apply the 4,096-unit limit (H14). `normalizeUrl` returns unusable text unchanged, so always call the check first | S |
| Code block bar | V `BS/blocks/code/src/code-toolbar/config.ts` | language, copy, wrap, line numbers, more | MIT | **Idea**: language and copy only | S |
| Callout keys | V `BS/blocks/callout/src/callout-keymap.ts`; V `AFP/callout/callout_block_shortcuts.dart` | Enter splits inside; Backspace at the start turns it back into text | MIT; AGPL-3.0 | **Idea** from BlockSuite's keymap; their callout has a free icon and colour, ours five fixed kinds | S |
| Toggle keys | V `AFP/toggle/toggle_block_shortcuts.dart` | `>` + space creates; Ctrl/Cmd+Enter opens and closes; Enter in the title adds a child | AGPL-3.0 | **Idea**; our trigger is `>>`, and the open/close shortcut needs a row in SHORTCUTS.md first | S |
| To-do and list numbers | P `BS/blocks/list/src/` | marker per level | MIT | **No**: CSS and Tiptap do it (see §3.4 for the number function) | — |
| Divider | P `BS/blocks/divider/src/` | — | MIT | **No**: StarterKit | — |
| Image resizing | V `BS/blocks/image/src/image-resize-manager.ts` | symmetric drag from the centre, 50 px minimum, no wider than the column, ratio kept, one undo step | MIT | **Idea**: check Tiptap's image options first | S |
| File block | P `BS/blocks/attachment/src/` | card with name, size, menu | MIT | **Idea**: ours holds only an attachment id | S |
| Formula editor | P `BS/inlines/latex/src/latex-node/latex-editor-menu.ts` | small editor under the formula | MIT | **Idea** | S |
| Closing brackets around a selection | V (first part) `BS/inlines/preset/src/keymap/bracket.ts` | typing `(` with text selected wraps it | MIT | **Later**: not in our spec | — |

### 6.4 Tables in detail

| Capability | BlockSuite (V, `BS/blocks/table/`) | AppFlowy (V, `AFP/simple_table/`) | prosemirror-tables (W) | Decision |
|---|---|---|---|---|
| Merge, split | **none**: no span in the model or adapters (searched) | **none** (searched) | yes | ProseMirror |
| Cell content | one text per cell | blocks | blocks | ProseMirror |
| Selecting a rectangle | yes | — (I) | yes | ProseMirror |
| Column resize | min 60, stored on release | min 36 | yes | ProseMirror; preview until release, so one undo step |
| Row and column handles | small pill over the first row and column, menu on click, drag after 10 px | similar | none | **Adapt BlockSuite** |
| Add bars | right, bottom and corner; click adds one; dragging outwards adds several, inwards removes **empty** ones only; a label shows the size | click only; dragging exists but is switched off | none | **Adapt BlockSuite** |
| Drag a row or column | copy follows the pointer, line shows the target | yes | command only | `linear-move.ts` for the target, `moveTableRow`/`moveTableColumn` for the change |
| Equal widths, page width | — | two menu entries, clamped to the minimum width | none | **Idea** from AppFlowy |
| Colours | row and column, eight names | row, column | attribute needed | own palette |
| Paste into cells | reads the first `<table>` as plain text, repeats it to fill the selection | — | keeps structure | ProseMirror. BlockSuite's version **loses formatting and spans** |
| Menu | insert, move, duplicate, clear, delete, colour | the same, plus header (first only), align, equal widths; delete hidden for the last row or column | — | **Idea** from both; we disable with a reason instead of hiding |

Traps when adapting (V for the code, I for the effect):

- `add-button.ts`: two loops use `continue` without moving on when a stored width is 0, which would never end. Rewrite them.
- `cell-select.ts` (`domToOffsets`) reads the column edges from the first row. With a merged header, our normal case, that is wrong. Take edges from `TableMap` and column widths instead; `linear-move.ts` then works unchanged because it only needs a list of edges.
- Dragging a row with merged cells is an open upstream problem (EDITOR §5.1). Disable the handle there until the tests of §5.4 pass.
- The handles exist only for the pointer. Every action must also be in the context menu.

### 6.5 Hazards for ported code

| Rule in EDITOR.md | Consequence |
|---|---|
| H2 no writing on open | several BlockSuite commands create a missing paragraph; never port that part |
| H11 whole characters | their positions are UTF-16 numbers inside one block; recompute with ProseMirror positions |
| H12, H13 | no new node or attribute may arrive with ported code unnoticed; adjust the Rust list in the same change |
| Production CSP has `style-src 'self'` (V, `tauri.conf.json`) | styles may be set through the DOM (`element.style`), not as HTML text with `style="…"`; run-time CSS libraries such as `@emotion/css`, used in BlockSuite's table, are out (I) |

## 7. Icons, fonts, illustrations

| Item | Used by | Licence | May we ship it? |
|---|---|---|---|
| `@blocksuite/icons` 2.2.17 | AFFiNE, BlockSuite (V, `yarn.lock`) | MIT, "Toeverything Technology (Hangzhou) Co., Ltd. and its affiliates" (W) | Allowed with notice. **Not recommended**: a second icon style. It has React and Lit builds only |
| `resources/flowy_icons/**` (about 750 SVG files) | AppFlowy (V) | no own notice; AGPL-3.0 through the root (I); the origin of single icons is not stated | **No** |
| **Lucide** (`@lucide/svelte`) | AFFiNE's admin pages use the React version (V) | ISC (W) | **Yes**, our choice already, together with the mobile set |
| Inter, Source Code Pro, IBM Plex Mono and others in `FE/component/src/fonts/` | AFFiNE (V) | OFL text beside each family (V) | We take fonts from their own publishers, not from here |
| Emoji list `FE/component/src/ui/icon-picker/picker/emoji/data/en.json` | AFFiNE; generated from `emojibase-data` (V) | MIT (W, package) | If an emoji picker is needed, use the package directly; it has other languages |
| Slash-menu pictures (`*/tooltips.ts`), empty-state drawings (`FE/component/src/ui/empty/`), onboarding pictures, stickers and templates (`FE/templates/`) | AFFiNE (V) | MIT by the root; origin of the pictures not stated; the stickers carry their own "Notice" pictures | **No**: brand artwork of another product |
| Logos and names of both products | — | trademarks | **No** |

## 8. Import, export, clipboard, databases

| Topic | Finding | For us |
|---|---|---|
| Markdown in BlockSuite | V: `unified`/`remark` with one adapter per block (`BS/shared/src/adapters/markdown/`, `BS/blocks/*/src/adapters/markdown*`) producing their own snapshots | **No code**: we use `@tiptap/markdown`. A second Markdown parser is not justified |
| Test cases | V: 56 Markdown, 38 HTML, 17 Notion HTML and 10 plain-text tests, among them nested and mixed lists, lists not starting at 1, indented code, links, tables, formulas, "dollar currency", callouts | **Adapt the inputs** (MIT); write the expected Tiptap result ourselves. Best value: currency versus formula, non-consecutive lists, Google Docs HTML |
| Dollar rule | V: `$` opens a formula only without a space after it, closes only without a space before it and no digit after it; an escaped `\$` is text | **Idea**; do not copy the file (§3.4) |
| Callouts | V: they read `[!💡]`, one emoji (`remark-callout.ts`) | **No**: ours is `[!note]` |
| Google Docs paste | V: the whole content arrives inside a `<b>`, which would make everything bold; they turn a `<b>` with block children into a `<div>` (`inline-to-block.ts`). AppFlowy detects the marker `docs-internal-guid-` (`paste_from_html.dart`) | **Adapt** the first rule on DOM nodes in `transformPastedHTML` |
| Text mixed with blocks in one `div` | V: `wrap-inline-element.ts` wraps the loose text in paragraphs | **Adapt** |
| Word and Excel paste | V: **neither project has special handling** (no `mso` or Office clean-up found); Excel is read as a plain table or tab-separated text | We build it ourselves with our own fixtures, as EDITOR §5.3 plans |
| Order of clipboard formats | V: BlockSuite: own format, Notion, HTML, images, plain text, files (`BS/foundation/src/clipboard.ts`). AppFlowy's code handles an image **before** HTML | Follow BlockSuite. Office programs may add a picture of the table, and image-first would paste that picture (I) |
| Address pasted over selected text | V: turns the selection into a link (`paste.ts`) | Tiptap's link extension offers this; test it |
| HTML safety | V: they use DOMPurify for display (`safe-html.ts`) | Ours stays the schema allow-list of [SECURITY.md](SECURITY.md) (H6) |
| Word import | V: `mammoth` → HTML → editor (`BS/widgets/linked-doc/src/transformers/docx.ts`) | Same plan as EDITOR §7.1, later |
| PDF, print | V (first part): copies the page into a hidden frame and prints it (`print-to-pdf.ts`) | **Idea** only; use a print stylesheet; a frame holding the note would need our own address in `frame-src`, which [SECURITY §4.2](SECURITY.md#42-embedded-websites) rules out |
| Databases, board, calendar | P: `BS/data-view/`, `BS/blocks/database/`; `AF/plugins/database/`, `AFR/flowy-database2/` | **No**: out of scope by our design |
| Interface texts | V: neither has Slovak in `FE/i18n/src/resources/` or `resources/translations/` | **No**: we have our own texts |

## 9. Rust code

| Candidate | Path | Licence | `tabula-core` | `tabula-store` | `tabula-notes` | Route |
|---|---|---|---|---|---|---|
| Snapshot, update log and clock tables | V `FE/native/schema/src/lib.rs` | MIT | never | allowed | allowed | **Idea**: already used in our design. Their updates are keyed by document **and time**, so two in the same instant need extra care; a counter avoids that (I) |
| Merging stored updates; empty update as `[0, 0]`; checking a lone update | V `FE/native/nbstore/src/doc.rs` | MIT | never | allowed | allowed | **Idea**: written for `y-octo` and `sqlx`; we use `yrs` |
| Update pool, blobs, sync clocks | P `FE/native/nbstore/src/{pool,blob,doc_sync}.rs` | MIT | never | allowed | — | **Idea** |
| Search index | V `FE/native/nbstore/Cargo.toml` uses `memory-indexer` | the crate is **AGPL-3.0-or-later** (W) although the code around it is MIT | never | not needed (FTS5) | — | **No** |
| `y-octo` 0.5.1 | V: dependency from crates.io, **not in the checkout** | MIT (W) | not as code | — | — | **No**: one CRDT engine, `yrs` (ADR-0001) |
| AFFiNE native helpers | V `packages/common/native/` | **Enterprise** | never | **never** | **never** | **No.** `FE/native` is MIT but **depends on this crate** (V), one more reason to take no Rust. `FE/native/src/hashcash.rs` has a namesake there: do not look for "the same" file in the wrong folder |
| HTML and plain text to blocks | V (entry), P (rest) `AFR/flowy-document/src/parser/external/` with test files in `tests/assets/{html,json,text}` | AGPL-3.0 | never | allowed | allowed, but see §3.2 | **No**: the editor parses HTML in the page |
| Folder and view handling | V (part) `AFR/flowy-folder/src/view_operation.rs` | AGPL-3.0 | never | allowed | — | **No**: bound to their collab format |
| Search | V (part) `AFR/flowy-search/` with `tantivy` | AGPL-3.0 | never | allowed | — | **No**: FTS5 |
| Document, folder and database CRDTs | `collab-*`, **not in the checkout** | AGPL-3.0 (W) | never | — | — | **No** (ADR-0001) |

**Result: no Rust code is worth taking for M1.** That also keeps `tabula-notes` free for the owner's choice LC-2.

## 10. How a reused file is handled

1. Search the source file for outside origins (§3.4).
2. The row in `docs/PROVENANCE.md` is written **before** the commit.
3. The code goes into its own file. Header for an **adapted** file:

```ts
// SPDX-License-Identifier: MIT AND (AGPL-3.0-only OR MPL-2.0)
// Adapted from AFFiNE/BlockSuite, <path>, commit 216fe12f27018d6eb1b35776bf8a5cb0d03cadb6
// Copyright (c) 2022-present TOEVERYTHING PTE. LTD. and its affiliates. (MIT)
// Our changes (<date>): <one line>. They may be used under AGPL-3.0-only or MPL-2.0.
```

A file copied with trivial changes keeps `SPDX-License-Identifier: MIT` and the same source and copyright lines; the `NOTICE` sentence covers it. Keep our own larger logic in separate files without this header, so that it stays AGPL-3.0-only.

4. No import or path into `reference/`. The gate (`scripts/check-deps.mjs`) finds such paths only in manifests and lockfiles (V), so the reviewer checks source files.
5. The reviewer compares the new file with the original and confirms that the row describes it.
6. Whoever works on `tabula-core` or `tabula-page` in the same task does not open these files (ADR-0004).

### 10.1 Ready to paste: `docs/PROVENANCE.md`

Paste a row only when its file is really added; correct the file names then. "MIT; changes also MPL-2.0" is short for the adapted header above.

```markdown
| `apps/desktop/src/lib/editor/table/drop-index.ts` | AFFiNE, `blocksuite/affine/shared/src/utils/drag-helper/linear-move.ts` and the type in `types.ts` beside it | 0.27.5, commit `216fe12f27018d6eb1b35776bf8a5cb0d03cadb6` | MIT | direct reuse | names, types | file header, `NOTICE` |
| `apps/desktop/src/lib/editor/table/{handles,add-bars}.*` | AFFiNE, `blocksuite/affine/blocks/table/src/` (`add-button.ts`, `add-button-css.ts`, `table-cell.ts`, `table-cell-css.ts`, `selection-controller.ts`) | same commit | MIT; changes also MPL-2.0 | adapted | Lit to Svelte; prosemirror-tables commands; merged cells; loops rewritten; keyboard access added | file header, `NOTICE` |
| `apps/desktop/src/lib/editor/slash/*` | AFFiNE, `blocksuite/affine/widgets/slash-menu/src/` (`utils.ts`, `types.ts`, `slash-menu-popover.ts`) and `blocksuite/affine/shared/src/utils/string.ts` | same commit | MIT; changes also MPL-2.0 | adapted | Lit to Svelte on `@tiptap/suggestion`; accent-insensitive; own items, texts and roles | file header, `NOTICE` |
| `apps/desktop/src/lib/editor/handle/*` | AFFiNE, `blocksuite/affine/widgets/drag-handle/src/` (`styles.ts`, `config.ts`, `components/add-block-widget.ts`, `watchers/pointer-event-watcher.ts`) | same commit | MIT; changes also MPL-2.0 | adapted | layer over `@tiptap/extension-drag-handle`; larger targets | file header, `NOTICE` |
| `apps/desktop/src/lib/editor/selection/*` | AFFiNE, `blocksuite/affine/widgets/page-dragging-area/src/` (`index.ts`, `utils.ts`) and `blocksuite/affine/shared/src/utils/auto-scroll.ts` | same commit | MIT; changes also MPL-2.0 | adapted (`auto-scroll`: direct reuse) | ProseMirror node ranges instead of block selections | file header, `NOTICE` |
| `apps/desktop/src/lib/editor/link/url.ts` and its test | AFFiNE, `blocksuite/affine/shared/src/utils/url.ts` and `blocksuite/affine/shared/src/__tests__/utils/url.unit.spec.ts` | same commit | MIT; changes also MPL-2.0 | adapted | fewer schemes, length limit | file header, `NOTICE` |
| `apps/desktop/src/lib/editor/paste/clean-html.ts` | AFFiNE, `blocksuite/affine/shared/src/adapters/html/rehype-plugins/` (`inline-to-block.ts`, `wrap-inline-element.ts`) | same commit | MIT; changes also MPL-2.0 | adapted | DOM nodes instead of a rehype tree | file header, `NOTICE` |
| `apps/desktop/src/lib/editor/**/*.test.ts` (named files) | AFFiNE, `blocksuite/affine/all/src/__tests__/adapters/` (`markdown.unit.spec.ts`, `html.unit.spec.ts`) | same commit | MIT; changes also MPL-2.0 | adapted test inputs | expected results rewritten for our schema | file header, `NOTICE` |
| `apps/desktop/src/lib/shell/tree/*` | AFFiNE, `packages/frontend/core/src/desktop/components/navigation-panel/tree/` (`node.tsx`, `node.css.ts`) | same commit | MIT; changes also MPL-2.0 | adapted | React to Svelte 5; own tokens; tree roles and keys added | file header, `NOTICE` |
| `apps/desktop/src/lib/shell/ResizePanel.svelte`, `sidebar.svelte.ts` | AFFiNE, `packages/frontend/component/src/components/resize-panel/` and `packages/frontend/core/src/modules/app-sidebar/` | same commit | MIT; changes also MPL-2.0 | adapted | React to Svelte 5; pointer events; keyboard resizing | file header, `NOTICE` |
| `apps/desktop/src/lib/shell/palette/*` | AFFiNE, `packages/frontend/core/src/modules/quicksearch/` (`entities/quick-search.ts`, `types/`, `views/cmdk.tsx`, `views/cmdk.css.ts`) | same commit | MIT; changes also MPL-2.0 | adapted | React to Svelte 5; selection rule rewritten; results from Rust | file header, `NOTICE` |
| `apps/desktop/src/lib/shell/settings/*` | AFFiNE, `packages/frontend/component/src/components/setting-components/` and `packages/frontend/core/src/desktop/dialogs/setting/` | same commit | MIT; changes also MPL-2.0 | adapted | React to Svelte 5; page instead of dialog; own tokens | file header, `NOTICE` |
| `apps/desktop/src/lib/shell/pages/*` | AFFiNE, `packages/frontend/core/src/components/explorer/` (`types.ts`, `display-preference.ts`, `display-menu/view-toggle.tsx`, `display-menu/order.tsx`, `docs-view/docs-list.tsx`, `docs-view/doc-list-item.tsx`) | same commit | MIT; changes also MPL-2.0 | adapted | React to Svelte 5; two views; sorting and grouping in Rust; own tokens | file header, `NOTICE` |
| `apps/desktop/src/lib/shell/inspector/*` | AFFiNE, `packages/frontend/core/src/modules/workbench/view/sidebar/` | same commit | MIT; changes also MPL-2.0 | adapted | React to Svelte 5; own tabs; tab roles and keys | file header, `NOTICE` |
| dependencies `@atlaskit/pragmatic-drag-and-drop`, `@atlaskit/pragmatic-drag-and-drop-hitbox` | npm | 4.0.2 and 3.0.1, pinned in `pnpm-lock.yaml` | Apache-2.0 | dependency, not copied | — | `NOTICE` |
```

Replacement rows for "Studied references":

```markdown
| AppFlowy | 0.11.4, commit `8fcee27d9bd93aad4ee0191d5d8d915d6a9a4e93` | AGPL-3.0 | local, git-ignored `reference/` | Block model, slash-menu and block-menu contents, breadcrumb shortening, table menu, two-layer token structure (ideas only). Never to be copied into `tabula-core` |
| AFFiNE / BlockSuite | 0.27.5, commit `216fe12f27018d6eb1b35776bf8a5cb0d03cadb6` | MIT, except `packages/backend` and `packages/common/native` (Enterprise licence, never used) and the BlockSuite docs (MPL-2.0). Reuse permitted by the owner 2026-12-30; rules in `docs/specs/REUSE_MAP.md` | local, git-ignored `reference/` | Storage layout; interface and editor interaction. Files taken are listed above |
```

### 10.2 Ready to paste: `NOTICE`

```text
AFFiNE and BlockSuite (parts of the interface and editor; files listed in docs/PROVENANCE.md)
  Copyright (c) 2022-present TOEVERYTHING PTE. LTD. and its affiliates.
  https://github.com/toeverything/AFFiNE, commit 216fe12f27018d6eb1b35776bf8a5cb0d03cadb6
  MIT License:

  Permission is hereby granted, free of charge, to any person obtaining a copy
  of this software and associated documentation files (the "Software"), to deal
  in the Software without restriction, including without limitation the rights
  to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
  copies of the Software, and to permit persons to whom the Software is
  furnished to do so, subject to the following conditions:

  The above copyright notice and this permission notice shall be included in all
  copies or substantial portions of the Software.

  THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
  IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
  FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
  AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
  LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
  OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
  SOFTWARE.

  A licence file in AFFiNE's repository also describes its client-side parts as
  MPL-2.0. As far as that applies, the files listed in docs/PROVENANCE.md are
  available under the Mozilla Public License 2.0, https://mozilla.org/MPL/2.0/,
  in source form in this repository.

Pragmatic drag and drop (dependency, if added)
  Atlassian. Apache License 2.0. https://github.com/atlassian/pragmatic-drag-and-drop
  (copy the copyright line and any NOTICE file from the installed package)
```

AppFlowy needs no `NOTICE` entry while only ideas are used.

### 10.3 Ready to paste: `README.md`, credits

Paste a row only when it has become true. The sentence above the table ("No code from these projects is in this repository unless …") can stay.

```markdown
| [AppFlowy](https://github.com/AppFlowy-IO/AppFlowy) and [AppFlowy-Collab](https://github.com/AppFlowy-IO/AppFlowy-Collab) | AGPL-3.0 | Block model with stable ids; slash, block and table menu contents; breadcrumb shortening; how its sync is laid out (porting it was rejected). Ideas only |
| [AFFiNE](https://github.com/toeverything/AFFiNE) / BlockSuite | MIT for the parts we use | Sidebar tree, resizable panels, command palette, slash menu, block handle and table controls are **adapted from its code**; also its snapshot plus update-log storage layout |
| [Pragmatic drag and drop](https://github.com/atlassian/pragmatic-drag-and-drop) | Apache-2.0 | Dependency: dragging in the sidebar tree |
```

## 11. Open points

| Point | Who | Before |
|---|---|---|
| Ask the publisher to confirm MIT for the client code; optional, §3.1 | owner | any time |
| `dragDropEnabled: false`, then test the block handle and file drop on Windows **and macOS** | implementer | any drag work |
| New dependency `@atlaskit/pragmatic-drag-and-drop`: licence is fine, last published in December 2026 (W); its size in the built app was not measured | implementer | sidebar tree |
| Whether equal `sortKey` values are repaired by the store | store author | drag to reorder |
| Not studied: `appflowy-editor` source, AFFiNE's canvas ("edgeless"), AI, cloud and mobile parts, and the inside of every row marked P | — | only if needed |
| Nothing was run: neither project was built, so all behaviour is read from source | — | — |

**Read first when implementing:** §4 with the Windows note, then `node.tsx`, `resize-panel.tsx` and `components/explorer/` for the shell; `slash-menu-popover.ts`, `add-button.ts` and `linear-move.ts` for the editor.
