# tabula-notes

The Rust side of a Tabula note (Yjs format, [ADR-0001](../../docs/adr/0001-crdt-engine.md), [ADR-0003](../../docs/adr/0003-editor-persistence-and-authority.md)): merges updates, holds back operations that are not ready, makes snapshots, reads the content. It never edits a note. Notes are edited only in the editor.

## Not ready for input from outside

**Do not give this crate input from outside (sync, import, any restore) until KI-23 in [KNOWN_ISSUES](../../docs/KNOWN_ISSUES.md) is closed (KI-9, quadratic time, belongs to it).** Until then only this app's own notes may be passed in. **Never call it on the interface thread:** some accepted inputs take minutes.

| The check | |
|---|---|
| does | refuse everything the editor cannot produce, before `yrs` sees it, with a typed error |
| does **not** | bound the memory or the time of every accepted update |

| Worst accepted input measured | |
|---|---|
| Memory, review of the version before | 142 kB took 7.3 GB, 2.5 MB took 13.4 GB. These inputs are refused now; others may exist |
| Memory, own search | 221 MiB, reading included. The same search had missed the inputs above, so this is not a bound |
| Time | 63 s for 944 kB (40,000 clients); 13 s for 560 kB (one attribute written 40,000 times), growing with the square: more than ten minutes at the largest accepted size (estimate) |

The guarantee will come from the operating system: outside operations are to be applied only in a **helper process** with a memory and a time limit, so that a miss costs one operation and never the app ([ADR-0003](../../docs/adr/0003-editor-persistence-and-authority.md), M1).

## What is in it

- `Note`: the readable content of one note. `apply` takes everything or nothing: check, apply to a scratch copy, write out, check again, reopen, compare.
- `Replica`: decides which operations may be used yet. The app uses this one.
- `lost_content`: what a merge and its repair swallowed although nobody deleted it, to be offered back (ADR-0003). It compares the two sides before the merge with the repaired result. Nothing calls it yet, because nothing is merged before there is sync. `tests/fixtures/recovery.mjs` makes its cases with the editor's own binding.
- `text_of_operations`: the text in operations that cannot be applied, put together as it was written. Corrections are followed; text of the missing operation itself is not there.
- `is_filling`: whether an operation only puts empty paragraphs into other blocks, for the caret.
- `is_update`: a quick look at what the own editor sends. Not a check.

## The check (`src/check.rs`)

Updates will one day come from outside, and `yrs` can be made to crash or to claim gigabytes by a few bytes. So every update, together with the stored state, is read here first, without recursion. Refusals are typed (`NoteError`) and change nothing.

**It is an allow-list.** Only what the editor's schema can write passes. The list is data, in one place: `mod allowed`. It is the tables of [EDITOR_SCHEMA.md](../../docs/specs/EDITOR_SCHEMA.md): a new block, attribute or mark goes into that file first, and a test fails while the two differ. Another test replays a recording of the spike's editor (`tests/fixtures/editor-schema.yjs`).

`Note::load_to_read` and `Replica::open_to_read` let unknown names through, for the read-only view of a note that a newer app wrote. Everything else is checked the same.

| Content | Allowed |
|---|---|
| Elements | the block names in `ELEMENTS`, in the root or in another element |
| Texts | in an element. They hold only characters and marks, never elements or values |
| Attributes | the names listed for that element; one string, number or boolean |
| `colwidth` | also a list of numbers |
| `sourceBlockIds` | a list of block ids, on any element that has a `blockId` |
| `aiMade`, `sourceSegments` | the same elements; one value |
| Marks | the names in `MARKS`, with the attributes listed there, or `null` where the mark ends |
| Everything else | refused: binary values, objects, `null` attributes, embedded content, subdocuments, other roots |

| Limit | Value | Why |
|---|---|---|
| One operation | 8 MiB | SYNC_CONTRACT §6.1 |
| One call, stored state included | 64 MiB | |
| Memory of one call | 256 MiB, a **target that the check does not guarantee** | the app's idle target is 250 MB. It refuses what it estimates to need more; see above |
| String in an attribute or a mark, link addresses included | 4,096 UTF-16 units | longer addresses rarely work anywhere. **The editor must cut or refuse longer ones on paste** (`data:` links, very long image descriptions) |
| `colwidth` | 1,000 numbers | the widest cell HTML allows |
| `sourceBlockIds` | 64 ids, each a UUID text of 36 characters | EDITOR.md §2 |
| Marks, counted for every run of characters they are on (400 bytes each, 100 more per attribute, and their text) | 32 MiB | `Note::content` repeats a link for each differently formatted piece of its text |
| Nesting | 128 levels | `yrs` recurses once per level |

Also refused: a client listed twice in one update (corrupts memory in `yrs`), gaps, circles, neighbours in different places, one id with two contents.

**Memory.** Each allowed item has a price (`mod cost`), measured and rounded up, and the sum may not pass the limit. The allow-list keeps out content that is copied once per neighbour, such as an element that cuts a marked text into runs. Joining is priced separately: `yrs` joins neighbouring pieces and keeps every intermediate result, so n pieces cost n². Deleted and kept pieces are not joined, but that only helps while the text itself is kept: values of an attribute are always charged, and so is all text in an element that was deleted in the same or an earlier update. A deletion that arrives later joins nothing (measured) and is not charged. The written-out note is compared with the note node by node, not as two whole trees.

Not measured: pieces that arrived in several updates and are then deleted together.

## `Replica`

The bytes of an update do not show that something is missing. Each `Operation` therefore says:

- `device` and `seq`: the writer's device and its own count for this note, from 1.
- `seen`: for each other device, the highest `seq` that was applied to the writer's live document when it closed the batch (at most 64 devices). Its own previous operation is implied by `seq`.

An operation is ready when its predecessor and everything in `seen` is ready. `receive` returns the operations that became ready, in the order an open editor must apply them; the others wait and are visible to nobody. `snapshot` is refused while anything waits, and names what it covers. `merge_snapshot` takes a snapshot into a loaded note. `news` gives what the next own operation has to list as `seen`, in portions of 64 devices.

## Tests

`cargo test -p tabula-notes`, also with `--release`: only then do the memory tests run at full size. Hostile inputs run in a process of their own under a hard memory limit. `TABULA_NOTES_ROUNDS` lengthens the random loop, `TABULA_NOTES_FIXTURES` replays other recordings.

`yrs` is pinned exactly, and the workspace must keep `panic = "unwind"`.
