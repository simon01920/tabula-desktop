# tools/dictionaries

Makes the dictionary packs of the spell-check (EDITOR §2.2) from pinned sources. Not part of the app, which reads the packs with a stricter reader of its own. **Nothing is published yet**: where the packs lie is the owner's open decision.

```
bash tools/dictionaries/fetch.sh            # sources/, by address and commit; data only, nothing is run
cd tools/dictionaries && cargo run --release -- build
```

`build` writes `out/`:

| Folder or file | For |
|---|---|
| `release/` | the files to upload. `<language>-<version>-<name>`, flat, because a GitHub release has no folders. The untouched originals lie beside them as `…-source-…`, for the licences |
| `catalogue.json` | replaces `apps/desktop/src-tauri/src/packs/catalogue.json`. It is compiled into the signed app and holds the hash of each manifest |
| `dictionaries/` | the same packs as if installed: `TABULA_DICTIONARIES=<this folder>` shows them to a development build |

**To offer packs:** upload `release/`, copy `catalogue.json`, set `BASE` in `packs/mod.rs` to the address of the folder or release. Until `BASE` is set, the app offers nothing.

## A pack

Plain files, no archive: `<language>.aff`, `<language>.dic` (UTF-8), the licence and readme files of the source, `CHANGES.txt` (what we changed, when, the source), for Slovak `repair.txt` and `repair.md`, and `manifest.json`:

```json
{ "format": 1, "language": "sk", "version": "2.4.9-1", "licence": "MPL-2.0", "source": "https://…",
  "dictionaries": [{ "rules": "sk.aff", "words": "sk.dic" }],
  "files": [{ "name": "sk.aff", "bytes": 228000, "sha256": "…" }] }
```

A language may have two dictionaries (British and American English). A version is the upstream version, `-`, and a number of ours that grows with every change.

## Rules

- A language gets a recipe (`src/recipes.rs`) only after a trial of its own, as in [spikes/spell/REPORT.md](../../spikes/spell/REPORT.md). Hungarian failed and has none.
- Every source file is pinned by address, commit and SHA-256. One that differs stops the build.
- Changes to a dictionary are one readable file in `repair/`, applied to a copy. Each line it takes out must be there exactly once.
- The same sources give the same bytes.
- **Before publishing:** the licence questions of the trial's report §6 (Czech: which GPL version), and a native speaker for Slovak and Czech.
