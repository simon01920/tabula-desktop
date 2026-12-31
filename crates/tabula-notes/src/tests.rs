// SPDX-License-Identifier: AGPL-3.0-only
mod editor_only;

use std::collections::BTreeMap;

use super::*;
use yrs::updates::encoder::Encode;
use yrs::{GetString, TransactionMut, XmlElementPrelim, XmlTextPrelim};

#[global_allocator]
static MEMORY: cap::Cap<std::alloc::System> = cap::Cap::new(std::alloc::System, usize::MAX);

/// Stands in for the editor: one update per edit, the way Yjs emits them.
struct Writer(Doc);

impl Writer {
    fn new(client: u64) -> Self {
        let options = Options {
            client_id: yrs::block::ClientID::new(client),
            skip_gc: true,
            offset_kind: OffsetKind::Utf16,
            ..Options::default()
        };
        Self(Doc::with_options(options))
    }
    fn edit(&self, change: impl FnOnce(&yrs::XmlFragmentRef, &mut TransactionMut)) -> Vec<u8> {
        let root = self.0.get_or_insert_xml_fragment(FIELD);
        let mut txn = self.0.transact_mut();
        change(&root, &mut txn);
        txn.encode_update_v1()
    }
    fn paragraph(&self, index: u32, id: &str, text: &str) -> Vec<u8> {
        self.edit(|root, txn| {
            let node = root.insert(txn, index, XmlElementPrelim::empty("paragraph"));
            node.insert_attribute(txn, "blockId", id);
            node.push_back(txn, XmlTextPrelim::new(text));
        })
    }
    fn receive(&self, update: &[u8]) {
        let update = Update::decode_v1(update).unwrap();
        self.0.transact_mut().apply_update(update).unwrap();
    }
}

fn text_of(note: &Note) -> String {
    note.plain_text().unwrap()
}

fn load(updates: &[Vec<u8>]) -> Note {
    Note::load(updates.iter().map(Vec::as_slice)).unwrap()
}

#[test]
fn reads_text_blocks_and_references() {
    let w = Writer::new(1);
    let ops = [
        w.paragraph(0, "A", "šťastie 🙂"),
        w.edit(|root, txn| {
            let node = root.push_back(txn, XmlElementPrelim::empty("homeworkBlock"));
            node.insert_attribute(txn, "taskId", "T-1");
        }),
    ];
    let note = load(&ops);
    assert_eq!(text_of(&note), "šťastie 🙂");
    let blocks = note.blocks().unwrap();
    assert_eq!(blocks[0].attrs["blockId"], "A");
    assert_eq!(
        (blocks[1].kind.as_str(), &blocks[1].attrs["taskId"]),
        ("homeworkBlock", &json!("T-1"))
    );
}

#[test]
fn duplicates_and_reordering_give_the_same_note() {
    let w = Writer::new(1);
    let ops: Vec<_> = (0..20)
        .map(|i| w.paragraph(i, &i.to_string(), "text"))
        .collect();
    let mut mixed: Vec<_> = ops.iter().chain(&ops).cloned().collect();
    mixed.reverse();
    let (a, b) = (load(&ops), load(&mixed));
    assert_eq!(a.content(), b.content());
    assert_eq!(a.clock(), b.clock());
}

#[test]
fn a_gap_is_refused_and_names_no_partial_result() {
    let w = Writer::new(1);
    let ops: Vec<_> = (0..3)
        .map(|i| w.paragraph(i, "x", &format!("p{i}")))
        .collect();
    let mut note = load(&ops[..1]);
    assert_eq!(note.apply([ops[2].as_slice()]), Err(NoteError::Incomplete));
    assert_eq!(text_of(&note), "p0");
    note.apply([ops[2].as_slice(), ops[1].as_slice()]).unwrap();
    assert_eq!(text_of(&note), "p0\np1\np2");
}

#[test]
fn deleting_text_leaves_the_state_vector_unchanged() {
    let w = Writer::new(1);
    let insert = w.paragraph(0, "A", "secret");
    let before = load(std::slice::from_ref(&insert));
    let delete = w.edit(|root, txn| root.remove(txn, 0));
    let after = load(&[insert, delete]);
    let sv = |n: &Note| n.doc.transact().state_vector().encode_v1();
    assert_eq!(sv(&before), sv(&after));
    assert_ne!(before.clock(), after.clock());
    assert_eq!(text_of(&after), "");
}

#[test]
fn late_offline_edit_merges_into_a_snapshot() {
    let (a, b) = (Writer::new(1), Writer::new(2));
    let base = a.paragraph(0, "A", "base");
    b.receive(&base);
    let late = b.paragraph(1, "B", "written offline");
    let mut ops = vec![base];
    ops.extend((1..50).map(|i| a.paragraph(i, "x", "more")));
    ops.push(a.edit(|root, txn| root.remove_range(txn, 0, 40)));
    let snapshot = load(&ops).state().to_vec();
    let mut from_snapshot = load(&[snapshot]);
    from_snapshot.apply([late.as_slice()]).unwrap();
    ops.push(late);
    let from_log = load(&ops);
    assert_eq!(from_snapshot.content(), from_log.content());
    assert_eq!(from_snapshot.clock(), from_log.clock());
    assert!(text_of(&from_snapshot).contains("written offline"));
}

#[test]
fn refused_bytes_change_nothing() {
    let w = Writer::new(1);
    let mut note = load(&[w.paragraph(0, "A", "kept")]);
    let (content, clock) = (note.content(), note.clock());
    let good = w.paragraph(1, "B", "part of a refused batch");
    assert!(matches!(
        note.apply([good.as_slice(), &[1, 2, 3]]),
        Err(NoteError::Decode(_))
    ));
    let too_large = vec![0; MAX_BYTES];
    assert!(matches!(
        note.apply([too_large.as_slice()]),
        Err(NoteError::TooLarge(_))
    ));
    assert_eq!((note.content(), note.clock()), (content, clock));
}

// ---------- operations ----------

fn seen(entries: &[(&str, u64)]) -> Seen {
    entries.iter().map(|(d, s)| ((*d).to_owned(), *s)).collect()
}

fn op<'a>(device: &'a str, seq: u64, seen: &'a Seen, bytes: &'a [u8]) -> Operation<'a> {
    Operation {
        device,
        seq,
        seen,
        bytes,
    }
}

/// The reviewer's case: `yrs` integrates past the gap and calls the result complete.
#[test]
fn a_missing_operation_of_the_same_device_is_noticed() {
    let w = Writer::new(1);
    let first = w.edit(|root, txn| {
        for i in 0..2 {
            let node = root.insert(txn, i, XmlElementPrelim::empty("paragraph"));
            node.push_back(txn, XmlTextPrelim::new(""));
        }
    });
    let type_in = |index, text| {
        w.edit(|root, txn| {
            let node = root.get(txn, index).unwrap().into_xml_element().unwrap();
            let node = node.get(txn, 0).unwrap().into_xml_text().unwrap();
            node.insert(txn, 0, text);
        })
    };
    let (second, third) = (type_in(0, "one"), type_in(1, "two"));
    let none = Seen::new();

    assert!(matches!(
        Note::load([first.as_slice(), &third]),
        Err(NoteError::Incomplete)
    ));
    let mut replica =
        Replica::open(None, [op("A", 1, &none, &first), op("A", 3, &none, &third)]).unwrap();
    assert_eq!((replica.is_complete(), replica.waiting()), (false, 1));
    assert_eq!(replica.snapshot(), Err(NoteError::Incomplete));
    assert_eq!(text_of(replica.note()), "");

    let ready = replica.receive([op("A", 2, &none, &second)]).unwrap();
    assert_eq!(ready, [("A".to_owned(), 2), ("A".to_owned(), 3)]);
    assert_eq!(text_of(replica.note()), "one\ntwo");
    let snapshot = replica.snapshot().unwrap();
    assert_eq!(snapshot.covers, seen(&[("A", 3)]));

    // Loading from it skips what it covers and still notices what is missing.
    let late = w.paragraph(2, "x", "three");
    let last = w.paragraph(3, "x", "four");
    let stored = [
        op("A", 2, &none, &second),
        op("A", 5, &none, &last),
        op("A", 4, &none, &late),
    ];
    let reopened = Replica::open(Some(&snapshot), stored).unwrap();
    assert!(reopened.is_complete());
    assert_eq!(text_of(reopened.note()), "one\ntwo\nthree\nfour");
    assert!(
        !Replica::open(Some(&snapshot), [stored[1]])
            .unwrap()
            .is_complete()
    );
}

/// The bytes of a deletion do not say what its writer had seen, so only `seen` can hold it back.
#[test]
fn a_deletion_waits_for_what_its_writer_had_seen() {
    let (a, b) = (Writer::new(1), Writer::new(2));
    let base = a.paragraph(0, "A", "old");
    b.receive(&base);
    let important = b.paragraph(1, "B", "important");
    a.receive(&important);
    let delete = a.edit(|root, txn| root.remove(txn, 0));
    let (none, knew_base, knew_b) = (Seen::new(), seen(&[("A", 1)]), seen(&[("B", 1)]));

    // Without the map nothing looks wrong, which is why bytes alone must not decide.
    assert_eq!(text_of(&load(&[base.clone(), delete.clone()])), "");

    let mut replica = Replica::open(
        None,
        [op("A", 1, &none, &base), op("A", 2, &knew_b, &delete)],
    )
    .unwrap();
    assert_eq!(text_of(replica.note()), "old");
    assert_eq!(replica.snapshot(), Err(NoteError::Incomplete));
    replica
        .receive([op("B", 1, &knew_base, &important)])
        .unwrap();
    assert!(replica.is_complete());
    assert_eq!(text_of(replica.note()), "important");
}

#[test]
fn refused_operations_change_nothing() {
    let w = Writer::new(1);
    let (one, two) = (w.paragraph(0, "A", "one"), w.paragraph(1, "B", "two"));
    let none = Seen::new();
    let mut replica = Replica::open(None, [op("A", 1, &none, &one)]).unwrap();
    let many: Seen = (0..=MAX_DEVICES as u64)
        .map(|i| (i.to_string(), 1))
        .collect();
    let own = seen(&[("A", 2)]);
    for bad in [
        vec![op("A", 0, &none, &two)],
        vec![op("A", 2, &many, &two)],
        vec![op("A", 2, &own, &two)],
        vec![op("A", 2, &none, &two), op("A", 2, &none, &one)],
        vec![op("A", 3, &none, &two), op("A", 2, &none, &[1, 2, 3])],
        // Claims to be ready but builds on something absent.
        vec![op("B", 1, &none, &w.paragraph(2, "C", "x"))],
    ] {
        assert!(replica.receive(bad).is_err());
        assert_eq!((replica.is_complete(), replica.waiting()), (true, 0));
        assert_eq!(text_of(replica.note()), "one");
    }
    replica.receive([op("A", 2, &none, &two)]).unwrap();
    assert_eq!(text_of(replica.note()), "one\ntwo");
}

// ---------- hostile bytes ----------

fn number(mut n: u64) -> Vec<u8> {
    let mut out = Vec::new();
    while n >= 0x80 {
        out.push(n as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
    out
}

fn string(s: &str) -> Vec<u8> {
    [number(s.len() as u64), s.as_bytes().to_vec()].concat()
}

/// One update of client 1 with these blocks and one deleted range.
fn update(start: u64, blocks: &[Vec<u8>], deleted: Option<(u64, u64)>) -> Vec<u8> {
    let mut out = [
        number(1),
        number(blocks.len() as u64),
        vec![1],
        number(start),
    ]
    .concat();
    out.extend(blocks.concat());
    match deleted {
        Some((at, len)) => out.extend([vec![1, 1, 1], number(at), number(len)].concat()),
        None => out.push(0),
    }
    out
}

fn under_root(root: &str) -> Vec<u8> {
    [vec![7, 1], string(root), vec![3], string("callout")].concat()
}

fn under(parent: u64) -> Vec<u8> {
    [vec![7, 0, 1], number(parent), vec![3], string("callout")].concat()
}

/// The parent is not written but copied from the neighbour on the left.
fn beside(left: u64) -> Vec<u8> {
    [vec![0x87, 1], number(left), vec![3], string("callout")].concat()
}

fn attribute(value: Vec<u8>) -> Vec<u8> {
    let blocks = [
        under_root(FIELD),
        [vec![0x28, 0, 1, 0], string("a"), vec![1], value].concat(),
    ];
    update(0, &blocks, None)
}

/// Sections of one element each for these clients and clocks, then a deletion section per client.
fn listed(sections: &[(u64, u64)], deletions: &[u64]) -> Vec<u8> {
    let mut out = number(sections.len() as u64);
    for (client, clock) in sections {
        out.extend([vec![1], number(*client), number(*clock), under_root(FIELD)].concat());
    }
    out.extend(number(deletions.len() as u64));
    for client in deletions {
        out.extend([number(*client), vec![1, 0, 1]].concat());
    }
    out
}

/// Client 1 with one element at `a` and, in a second section, one at `b`.
fn twice(name_a: &str, a: u8, name_b: &str, b: u8) -> Vec<Vec<u8>> {
    let section = |clock, name| {
        [
            vec![1, 1, clock, 7, 1],
            string(FIELD),
            vec![3],
            string(name),
        ]
        .concat()
    };
    vec![[vec![2], section(a, name_a), section(b, name_b), vec![0]].concat()]
}

/// `n` pieces of `size` ids after id `from`, and a deletion list with `first` and every second piece.
/// It looks as if deleted and kept pieces took turns, but all are deleted, so all are joined.
fn pieces(from: u64, n: u64, size: u64, info: u8, content: &[u8]) -> (Vec<Vec<u8>>, Vec<u8>) {
    let made = (0..n).map(|i| after(info, from + i * size, content.to_vec()));
    let ranges = (0..n / 2).flat_map(|i| [number(from + 2 * i * size), number(size)].concat());
    (made.collect(), ranges.collect())
}

/// The recipes of the fourth review and variants.
fn joined_after_deletion() -> Vec<(&'static str, Vec<Vec<u8>>)> {
    let deleting = |start: u64, blocks: &[Vec<u8>], count: u64, ranges: &[u8]| {
        let mut out = update(start, blocks, None);
        out.pop();
        out.extend([vec![1, 1], number(count), ranges.to_vec()].concat());
        out
    };
    let values = |n: u64, size: u64| {
        let content = [number(size), vec![120; size as usize]].concat();
        let (more, ranges) = pieces(2, n, size, 0x88, &content);
        let first = [vec![0x28, 0, 1, 0], string("blockId"), vec![1, 120]].concat();
        let blocks = [vec![under_root(FIELD), first], more].concat();
        vec![deleting(0, &blocks, n / 2, &ranges)]
    };
    let letters = |n: u64, size: u64| pieces(3, n, size, 0x84, &string(&"a".repeat(size as usize)));
    let start = [text_block(), vec![typed("a")]].concat();
    let one_update = |gone: [u8; 2], n: u64, size: u64| {
        let (more, ranges) = letters(n, size);
        let blocks = [start.clone(), more].concat();
        vec![deleting(
            0,
            &blocks,
            n / 2 + 1,
            &[gone.to_vec(), ranges].concat(),
        )]
    };
    let (more, ranges) = letters(8_000, 100);
    let element_deleted = vec![0, 1, 1, 1, 0, 1];
    let text_in_nested = |gone: u8| {
        // Ids: 0 callout, 1 callout inside it, 2 its text, 3 a letter.
        let text = [
            vec![7, 0, 1, 1, 6],
            [vec![4, 0, 1, 2], string("a")].concat(),
        ];
        let (more, ranges) = pieces(4, 8_000, 100, 0x84, &string(&"a".repeat(100)));
        let blocks = [vec![under_root(FIELD), under(0)], text.to_vec(), more].concat();
        vec![deleting(
            0,
            &blocks,
            4_001,
            &[vec![gone, 1], ranges].concat(),
        )]
    };
    vec![
        ("memory, 1,500 times 10 values", values(1_500, 10)),
        ("memory, 4,000 times 10 values", values(4_000, 10)),
        ("memory, 8,000 times 10 values", values(8_000, 10)),
        ("memory, 30,000 values", values(30_000, 1)),
        (
            "memory, 20,000 times 10 letters",
            one_update([0, 1], 20_000, 10),
        ),
        (
            "memory, 8,000 times 100 letters",
            one_update([0, 1], 8_000, 100),
        ),
        (
            "memory, 8,000 times 300 letters",
            one_update([0, 1], 8_000, 300),
        ),
        (
            "memory, only the text is deleted",
            one_update([1, 1], 8_000, 100),
        ),
        ("memory, the outer element is deleted", text_in_nested(0)),
        ("memory, the inner element is deleted", text_in_nested(1)),
        (
            "memory, the element is deleted before the letters come",
            vec![
                update(0, &start, None),
                element_deleted,
                deleting(3, &more, 4_000, &ranges),
            ],
        ),
    ]
}

/// A pasted code block, one character removed at many places, then the whole block deleted. The same
/// from the real editor is `tests/fixtures/editor-code-block.yjs`.
#[test]
fn deleting_a_much_edited_text_is_accepted() {
    let cases = [("1,500 places", 1_500), ("4,000 places", 4_000)];
    in_children(
        "deleting_a_much_edited_text_is_accepted",
        &cases.map(|c| c.0),
        |i| {
            let places = cases[i].1;
            let w = Writer::new(1);
            let mut note = load(&[w.paragraph(0, "A", &"a line of code; ".repeat(6_250))]);
            let edits: Vec<Vec<u8>> = (0..places)
                .map(|i| {
                    w.edit(|root, txn| {
                        let node = root.get(txn, 0).unwrap().into_xml_element().unwrap();
                        let text = node.get(txn, 0).unwrap().into_xml_text().unwrap();
                        text.remove_range(txn, i * (100_000 / places - 1), 1);
                    })
                })
                .collect();
            note.apply(edits.iter().map(Vec::as_slice)).unwrap();
            let before = MEMORY.allocated();
            let delete = w.edit(|root, txn| root.remove(txn, 0));
            note.apply([delete.as_slice()]).unwrap();
            println!("peak {} MiB", (MEMORY.max_allocated() - before) >> 20);
            assert_eq!(note.content(), Ok(json!([])));
            // It must stay usable, and open again.
            note.apply([w.paragraph(0, "B", "after").as_slice()])
                .unwrap();
            assert_eq!(text_of(&load(&[note.state().to_vec()])), "after");
        },
    );
}

/// While the text is kept, its deleted and kept pieces really stay apart.
#[test]
fn many_deletions_in_a_kept_text_are_accepted() {
    in_children(
        "many_deletions_in_a_kept_text_are_accepted",
        &["both ways"],
        |_| {
            many_deletions();
        },
    );
}

fn many_deletions() {
    let (more, ranges) = pieces(3, 8_000, 100, 0x84, &string(&"a".repeat(100)));
    let blocks = [text_block(), vec![typed("a")], more].concat();
    let mut bytes = update(0, &blocks, None);
    bytes.pop();
    bytes.extend([vec![1, 1], number(4_000), ranges].concat());
    let mut note = load(std::slice::from_ref(&bytes));
    assert_eq!(text_of(&note).len(), 400_001);
    // Deleting the element afterwards joins nothing, however it arrives.
    let delete = vec![0, 1, 1, 1, 0, 1];
    let whole = load(&[bytes, delete.clone()]);
    note.apply([delete.as_slice()]).unwrap();
    assert_eq!(note.content(), Ok(json!([])));
    assert_eq!(whole.clock(), note.clock());
}

fn hostile() -> Vec<(&'static str, Vec<Vec<u8>>)> {
    let nested = |open: &[u8], levels| [open.repeat(levels), vec![126]].concat();
    let chain = |root, levels: u64| {
        let mut blocks = vec![under_root(root)];
        blocks.extend((0..levels - 1).map(under));
        blocks
    };
    let deletion = vec![0, 1, 1, 1, 0, 1];
    // Two blocks per level: a child, then a neighbour that carries the next level.
    let mut zigzag = vec![under_root(FIELD)];
    for i in 0..30_000 {
        zigzag.push(under(2 * i));
        zigzag.push(beside(2 * i + 1));
    }
    let whole = chain(FIELD, 60_000);
    let mut cases = joined_after_deletion();
    cases.extend(vec![
        (
            "arrays, 10,000 deep",
            vec![attribute(nested(&[117, 1], 10_000))],
        ),
        (
            "arrays, 1,000,000 deep",
            vec![attribute(nested(&[117, 1], 1_000_000))],
        ),
        (
            "maps, 100,000 deep",
            vec![attribute(nested(&[118, 1, 0], 100_000))],
        ),
        (
            "arrays, one level too deep",
            vec![attribute(nested(&[117, 1], MAX_DEPTH + 1))],
        ),
        (
            "JSON mark, 100,000 deep",
            vec![update(
                0,
                &[
                    [vec![7, 1], string(FIELD), vec![6]].concat(),
                    [
                        vec![6, 0, 1, 0],
                        string("bold"),
                        string(&"[".repeat(100_000)),
                    ]
                    .concat(),
                ],
                None,
            )],
        ),
        (
            "elements in the note, then deleted",
            vec![update(0, &whole, None), deletion.clone()],
        ),
        (
            "elements deleted in the same update",
            vec![update(0, &whole, Some((0, 1)))],
        ),
        (
            "another root, 60,000 elements deep",
            vec![update(0, &chain("other", 60_000), None), deletion.clone()],
        ),
        (
            "elements through neighbours",
            vec![update(0, &zigzag, None), deletion.clone()],
        ),
        (
            "elements in two halves, second half first",
            vec![
                update(30_000, &whole[30_000..], None),
                update(0, &whole[..30_000], None),
                deletion,
            ],
        ),
        (
            "the 10 bytes of y-crdt #720",
            vec![vec![1, 1, 0, 0, 0x52, 0, 0, 0, 0, 0]],
        ),
        (
            "an element inside itself",
            vec![update(0, &[under(0)], None)],
        ),
        (
            "neighbours in a circle",
            vec![update(0, &[beside(1), beside(0)], None)],
        ),
        (
            "another root",
            vec![update(0, &[under_root("other")], None)],
        ),
        (
            "a subdocument",
            vec![update(
                0,
                &[[vec![9, 1], string(FIELD), string("id"), vec![127]].concat()],
                None,
            )],
        ),
        (
            "an embedded array type",
            vec![update(
                0,
                &[[vec![7, 1], string(FIELD), vec![0]].concat()],
                None,
            )],
        ),
        (
            "a huge deleted length",
            vec![update(
                0,
                &[[vec![1, 1], string(FIELD), number(u64::from(u32::MAX))].concat()],
                None,
            )],
        ),
        (
            "lengths that add up past the limit",
            vec![update(
                0,
                &[
                    [vec![1, 1], string(FIELD), number(0x7fff_fffe)].concat(),
                    [vec![0x81, 1, 0], number(0x7fff_fffe)].concat(),
                ],
                None,
            )],
        ),
        ("four billion clients", vec![number(u64::from(u32::MAX))]),
        (
            "four billion blocks",
            vec![[vec![1], number(u64::from(u32::MAX)), vec![1, 0]].concat()],
        ),
        (
            "four billion values",
            vec![attribute([vec![117], number(u64::from(u32::MAX))].concat())],
        ),
        ("only a hole", vec![update(0, &[vec![10, 5]], None)]),
        ("a deletion of nothing", vec![vec![0, 1, 1, 1, 0, 1]]),
        (
            "one id, two parents",
            vec![
                update(0, &[under_root(FIELD), under(0)], None),
                update(0, &[under_root(FIELD), beside(0)], None),
            ],
        ),
        (
            "an array type",
            vec![update(
                0,
                &[[vec![7, 1], string(FIELD), vec![0]].concat()],
                None,
            )],
        ),
        (
            "a map type",
            vec![update(
                0,
                &[[vec![7, 1], string(FIELD), vec![1]].concat()],
                None,
            )],
        ),
        (
            "a text type",
            vec![update(
                0,
                &[[vec![7, 1], string(FIELD), vec![2]].concat()],
                None,
            )],
        ),
        (
            "a fragment type",
            vec![update(
                0,
                &[[vec![7, 1], string(FIELD), vec![4]].concat()],
                None,
            )],
        ),
        (
            "a hook type",
            vec![update(
                0,
                &[[vec![7, 1], string(FIELD), vec![5]].concat()],
                None,
            )],
        ),
        (
            "a link type",
            vec![update(
                0,
                &[[vec![7, 1], string(FIELD), vec![7]].concat()],
                None,
            )],
        ),
        (
            "a document type",
            vec![update(
                0,
                &[[vec![7, 1], string(FIELD), vec![9]].concat()],
                None,
            )],
        ),
        (
            "an undefined type",
            vec![update(
                0,
                &[[vec![7, 1], string(FIELD), vec![15]].concat()],
                None,
            )],
        ),
        ("nothing", vec![vec![]]),
        (
            "an element inside its child",
            vec![update(0, &[under(1), under(0)], None)],
        ),
        (
            "arrays, 500,000 deep",
            vec![attribute(nested(&[117, 1], 500_000))],
        ),
        (
            "arrays and maps in turn",
            vec![attribute(nested(&[117, 1, 118, 1, 0], 5_000))],
        ),
        (
            "a root without a name",
            vec![update(0, &[under_root("")], None)],
        ),
        (
            "a client id over 53 bits",
            vec![
                [
                    vec![1, 1],
                    number(1 << 53),
                    vec![0],
                    under_root(FIELD),
                    vec![0],
                ]
                .concat(),
            ],
        ),
        (
            "a clock over 31 bits",
            vec![update(1 << 31, &[under_root(FIELD)], None)],
        ),
        (
            "a padded number",
            vec![[vec![0x81, 0, 1, 1, 0], under_root(FIELD), vec![0]].concat()],
        ),
        ("a number that never ends", vec![vec![0xff; 40]]),
        ("twice, the 34 bytes of the review", twice("p", 0, "p", 0)),
        ("twice, different content", twice("p", 0, "q", 0)),
        ("twice, in reverse order", twice("p", 1, "q", 0)),
        ("twice, in order", twice("p", 0, "q", 1)),
        (
            "twice, another client between",
            vec![listed(&[(1, 0), (2, 0), (1, 1)], &[])],
        ),
        (
            "twice, three times",
            vec![listed(&[(1, 0), (1, 1), (1, 2)], &[])],
        ),
        (
            "twice, once without blocks",
            vec![[vec![2, 0, 1, 0, 1, 1, 0], under_root(FIELD), vec![0]].concat()],
        ),
        ("twice in the deletions", vec![listed(&[(1, 0)], &[1, 1])]),
        (
            "twice in the deletions, another between",
            vec![listed(&[(1, 0), (2, 0)], &[1, 2, 1])],
        ),
        (
            "twice, three times in the deletions",
            vec![listed(&[(1, 0)], &[1, 1, 1])],
        ),
        (
            "memory, 30 million nulls side by side",
            vec![attribute_values(30_000_000, vec![126; 30_000_000])],
        ),
        (
            "memory, 8 MB of nulls",
            vec![attribute_values(8_000_000, vec![126; 8_000_000])],
        ),
        (
            "memory, 8 MB of nulls in an array",
            vec![attribute(
                [vec![117], number(8_000_000), vec![126; 8_000_000]].concat(),
            )],
        ),
        (
            "memory, 8 MB of maps",
            vec![attribute(
                [
                    vec![117],
                    number(2_000_000),
                    [118, 1, 0, 126].repeat(2_000_000),
                ]
                .concat(),
            )],
        ),
        (
            "memory, 8 MB of collected blocks",
            vec![update(0, &vec![vec![0, 1]; 4_000_000], None)],
        ),
        (
            "memory, shared by four values",
            vec![{
                let value = [number(1_000_000), vec![126; 1_000_000]].concat();
                let block = |name| [vec![0x28, 0, 1, 0], string(name), value.clone()].concat();
                update(
                    0,
                    &[
                        under_root(FIELD),
                        block("a"),
                        block("b"),
                        block("c"),
                        block("d"),
                    ],
                    None,
                )
            }],
        ),
        (
            "memory, shared by four updates",
            (0..4)
                .map(|i| {
                    let block = [
                        vec![0x28, 0, 1, 0],
                        string("a"),
                        number(1_000_000),
                        vec![126; 1_000_000],
                    ]
                    .concat();
                    if i == 0 {
                        update(0, &[under_root(FIELD), block], None)
                    } else {
                        update(1 + i * 1_000_000, &[block], None)
                    }
                })
                .collect(),
        ),
    ]);
    cases
}

/// Every way in, and after a refusal the note must be untouched and still usable.
fn attack(updates: &[Vec<u8>]) -> bool {
    let w = Writer::new(9);
    let first = w.paragraph(0, "A", "kept");
    let next = w.paragraph(1, "B", "after");
    let none = Seen::new();
    let mut refused = Note::load(updates.iter().map(Vec::as_slice)).is_err();
    let mut note = load(std::slice::from_ref(&first));
    let mut replica = Replica::open(None, [op("A", 1, &none, &first)]).unwrap();
    for (i, bytes) in updates.iter().enumerate() {
        refused |= note.apply([bytes.as_slice()]).is_err();
        refused |= replica
            .receive([op("X", i as u64 + 1, &none, bytes)])
            .is_err();
        note.apply([[0, 0].as_slice()]).unwrap();
        replica.receive([]).unwrap();
    }
    note.apply([next.as_slice()]).unwrap();
    replica.receive([op("A", 2, &none, &next)]).unwrap();
    for note in [&note, replica.note()] {
        assert!(text_of(note).contains("kept"));
        assert!(text_of(note).contains("after"));
        load(&[note.state().to_vec()]);
    }
    refused
}

/// Runs one case of a test in a process of its own, because the failure looked for is the end of the
/// process. Half the usual stack; an allocation beyond `MAX_MEMORY` plus the input fails, and running
/// for five minutes does too: both end the process.
fn in_children(test: &str, names: &[&str], run: impl Fn(usize)) {
    const CHILD: &str = "TABULA_NOTES_CASE";
    if let Ok(case) = std::env::var(CHILD) {
        MEMORY.set_limit(MEMORY.allocated() + MAX_MEMORY).unwrap();
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_secs(300));
            eprintln!("took too long");
            std::process::abort();
        });
        return run(case.parse().unwrap());
    }
    let me = std::env::current_exe().unwrap();
    let mut failed = Vec::new();
    for (i, name) in names.iter().enumerate() {
        let done = std::process::Command::new(&me)
            .args(["--exact", "--nocapture", &format!("tests::{test}")])
            .env(CHILD, i.to_string())
            .env("RUST_MIN_STACK", "1048576")
            .output()
            .unwrap();
        let shown = String::from_utf8_lossy(&done.stdout);
        println!(
            "{name}: {}",
            shown.lines().find(|l| l.starts_with("peak")).unwrap_or("-")
        );
        if !done.status.success() || !shown.contains("1 passed") {
            let error = String::from_utf8_lossy(&done.stderr);
            failed.push(format!("{name}: {}\n{error}", done.status));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn hostile_updates_are_refused_and_never_end_the_process() {
    let cases = hostile();
    let names: Vec<&str> = cases.iter().map(|c| c.0).collect();
    in_children(
        "hostile_updates_are_refused_and_never_end_the_process",
        &names,
        |i| {
            let (name, updates) = &cases[i];
            assert!(attack(updates), "{name}: accepted");
            let all = Note::load(updates.iter().map(Vec::as_slice));
            let expected = match *name {
                n if n.starts_with("elements") || n.starts_with("arrays") => NoteError::TooDeep,
                n if n.starts_with("twice") => malformed_twice(),
                n if n.starts_with("memory") => NoteError::TooMuchMemory,
                _ => return,
            };
            assert_eq!(all.err(), Some(expected), "{name}");
        },
    );
}

fn malformed_twice() -> NoteError {
    NoteError::Decode("a client listed twice".to_owned())
}

/// Strange but allowed: must survive everything done with a note afterwards.
#[test]
fn odd_updates_never_end_the_process() {
    let collected_parent = update(
        0,
        &[under_root(FIELD), vec![0, 1], under(1), beside(2), under(3)],
        None,
    );
    let chain: Vec<Vec<u8>> = (0..400)
        .map(|i| {
            let block = if i == 0 {
                under_root(FIELD)
            } else {
                under(i - 1)
            };
            update(i, &[block], None)
        })
        .collect();
    let wide: Vec<Vec<u8>> = std::iter::once(under_root(FIELD))
        .chain((0..50_000).map(beside))
        .collect();
    let crowd = [
        number(30_000),
        (1..=30_000)
            .flat_map(|c| [vec![1], number(c), vec![0], under_root(FIELD)].concat())
            .collect(),
        vec![0],
    ]
    .concat();
    let cases = [
        (
            "a parent copied across a collected block",
            vec![collected_parent],
        ),
        ("a chain built over 400 updates", chain),
        ("50,000 neighbours", vec![update(0, &wide, None)]),
        ("30,000 clients at one place", vec![crowd]),
        (
            "an element deleted with its child",
            vec![update(0, &[under_root(FIELD), under(0)], Some((0, 1)))],
        ),
    ];
    let names: Vec<&str> = cases.iter().map(|c| c.0).collect();
    in_children("odd_updates_never_end_the_process", &names, |i| {
        attack(&cases[i].1);
    });
}

/// Each shape as large as the check lets through. The process may not use more than `MAX_MEMORY`.
#[test]
fn content_near_the_memory_limit_stays_below_it() {
    let shapes = shapes();
    let names: Vec<&str> = shapes.iter().map(|s| s.0).collect();
    in_children(
        "content_near_the_memory_limit_stays_below_it",
        &names,
        |i| {
            MEMORY.set_limit(usize::MAX).unwrap();
            let accepted =
                |n| check::check(shapes[i].1(n).iter().map(Vec::as_slice), Names::Known).is_ok();
            let mut low = 1_000;
            while low < 20_000_000 && accepted(low * 2) {
                low *= 2;
            }
            while low < 20_000_000 && accepted(low + low / 10) {
                low += low / 10;
            }
            if cfg!(debug_assertions) {
                // The full size takes minutes without optimisation; run with --release for it.
                low /= 8;
            }
            let mut updates = shapes[i].1(low);
            let before = MEMORY.allocated();
            MEMORY.set_limit(before + MAX_MEMORY).unwrap();
            let mut started = std::time::Instant::now();
            // Some content needs more once applied, and is refused then.
            let note = loop {
                match Note::load(updates.iter().map(Vec::as_slice)) {
                    Ok(note) => break note,
                    Err(error) => assert_eq!(error, NoteError::TooMuchMemory),
                }
                low -= low / 10;
                updates = shapes[i].1(low);
                started = std::time::Instant::now();
            };
            // Reading an accepted note must fit as well.
            note.blocks().unwrap();
            let size: usize = updates.iter().map(Vec::len).sum();
            let peak = MEMORY.max_allocated().saturating_sub(before) >> 20;
            println!(
                "peak at most {peak} MiB, n = {low}, {size} bytes, {:?}",
                started.elapsed()
            );
        },
    );
}

type Shape = (&'static str, Box<dyn Fn(usize) -> Vec<Vec<u8>>>);
type OneUpdate = (&'static str, Box<dyn Fn(usize) -> Vec<u8>>);

/// A block placed after id `i - 1`.
fn after(info: u8, i: u64, content: Vec<u8>) -> Vec<u8> {
    [vec![info, 1], number(i - 1), content].concat()
}

/// An element and a text inside it: ids 0 and 1.
fn text_block() -> Vec<Vec<u8>> {
    vec![under_root(FIELD), vec![7, 0, 1, 0, 6]]
}

/// Characters at the start of that text, from id 2.
fn typed(s: &str) -> Vec<u8> {
    [vec![4, 0, 1, 1], string(s)].concat()
}

fn mark(name: &str, json: &str) -> Vec<u8> {
    [string(name), string(json)].concat()
}

/// `first`, then `n` blocks made from their ids.
fn blocks(first: Vec<Vec<u8>>, n: usize, each: impl Fn(u64) -> Vec<u8>) -> Vec<u8> {
    let from = first.len() as u64;
    let more = (from..from + n as u64).map(each);
    update(0, &first.into_iter().chain(more).collect::<Vec<_>>(), None)
}

/// Content that is small as bytes and large in memory, by number of items. Only what the editor
/// could write; the rest is in `editor_only`.
fn shapes() -> Vec<Shape> {
    let start = || vec![under_root(FIELD), under(0)];
    let a = || [text_block(), vec![typed("a")]].concat();
    let long_text = |s: &'static str| {
        move |n: usize| update(0, &[text_block(), vec![typed(&s.repeat(n))]].concat(), None)
    };
    /// Marks or characters inside a long text, each between two of its characters.
    fn cuts(n: usize, info: u8, content: impl Fn(u64) -> Vec<u8>) -> Vec<Vec<u8>> {
        let long = typed(&"a".repeat(2 * n + 2));
        let cuts = (0..n as u64).map(|i| {
            let (left, right) = (number(2 * i + 2), number(2 * i + 3));
            [vec![0xc0 | info, 1], left, vec![1], right, content(i)].concat()
        });
        let mut other = [vec![1], number(n as u64), vec![2, 0]].concat();
        other.extend(cuts.flatten());
        other.push(0);
        vec![update(0, &[text_block(), vec![long]].concat(), None), other]
    }
    let one: Vec<OneUpdate> = vec![
        (
            "collected blocks",
            Box::new(move |n| blocks(start(), n, |_| vec![0, 1])),
        ),
        (
            "deleted blocks",
            Box::new(move |n| blocks(start(), n, |i| after(0x81, i, vec![1]))),
        ),
        (
            "elements",
            Box::new(move |n| blocks(start(), n, |i| beside(i - 1))),
        ),
        (
            "empty texts",
            Box::new(move |n| blocks(start(), n, |i| after(0x87, i, vec![6]))),
        ),
        (
            "elements with a text each",
            Box::new(move |n| {
                blocks(start(), n, |i| match i % 2 {
                    0 => beside(if i == 2 { 1 } else { i - 2 }),
                    _ => [vec![7, 0, 1], number(i - 1), vec![6]].concat(),
                })
            }),
        ),
        (
            "elements with five attributes each",
            Box::new(move |n| {
                blocks(vec![under_root(FIELD)], n, |i| {
                    let own = (i - 1) / 6 * 6 + 1;
                    let name = match (i - 1) % 6 {
                        0 => {
                            return [
                                vec![0x87, 1],
                                number(if i == 1 { 0 } else { i - 6 }),
                                vec![3],
                                string("tableCell"),
                            ]
                            .concat();
                        }
                        1 => "blockId",
                        2 => "colspan",
                        3 => "rowspan",
                        4 => "colwidth",
                        _ => "align",
                    };
                    [vec![0x28, 0, 1], number(own), string(name), vec![1, 120]].concat()
                })
            }),
        ),
        (
            "lists of column widths",
            Box::new(|n| {
                let list = [vec![117], number(1_000), [125, 1].repeat(1_000)].concat();
                let cell = |i: u64| {
                    let place = match i {
                        0 => [vec![7, 1], string(FIELD)].concat(),
                        _ => [vec![0x87, 1], number(i - 2)].concat(),
                    };
                    [place, vec![3], string("tableCell")].concat()
                };
                let cells = (0..n as u64 / 1_000).flat_map(|i| {
                    let width = [vec![0x28, 0, 1], number(2 * i), string("colwidth"), vec![1]];
                    [cell(2 * i), [width.concat(), list.clone()].concat()]
                });
                update(0, &cells.collect::<Vec<_>>(), None)
            }),
        ),
        (
            "lists of source blocks",
            Box::new(|n| {
                let id = [vec![119], string("6B0E6A3C-1B7D-4C52-9E0B-3C8D4A6F2E11")].concat();
                let list = [vec![117], number(64), id.repeat(64)].concat();
                let cell = |i: u64| {
                    let place = match i {
                        0 => [vec![7, 1], string(FIELD)].concat(),
                        _ => [vec![0x87, 1], number(i - 2)].concat(),
                    };
                    [place, vec![3], string("tableCell")].concat()
                };
                let cells = (0..n as u64 / 64).flat_map(|i| {
                    let width = [
                        vec![0x28, 0, 1],
                        number(2 * i),
                        string("sourceBlockIds"),
                        vec![1],
                    ];
                    [cell(2 * i), [width.concat(), list.clone()].concat()]
                });
                update(0, &cells.collect::<Vec<_>>(), None)
            }),
        ),
        (
            "one attribute written again and again",
            Box::new(move |n| {
                blocks(start(), n, |i| match i {
                    2 => [vec![0x28, 0, 1, 0], string("kind"), vec![1, 120]].concat(),
                    _ => after(0x88, i, vec![1, 120]),
                })
            }),
        ),
        (
            "attribute values side by side",
            Box::new(|n| {
                let head = [vec![0x28, 0, 1, 0], string("kind"), number(n as u64)].concat();
                let block = [head, vec![120; n]].concat();
                update(0, &[under_root(FIELD), block], None)
            }),
        ),
        (
            "single characters",
            Box::new(move |n| blocks(a(), n, |i| after(0x84, i, string("a")))),
        ),
        (
            "marks",
            Box::new(move |n| {
                blocks(a(), n, |i| {
                    let name = if i % 2 == 0 { "bold" } else { "link" };
                    after(0x86, i, mark(name, "{}"))
                })
            }),
        ),
        (
            "marked characters",
            Box::new(move |n| {
                blocks(a(), n, |i| match i % 2 {
                    0 => after(0x84, i, string("a")),
                    _ => after(0x86, i, mark("bold", "{}")),
                })
            }),
        ),
        (
            "every mark on every run",
            Box::new(move |n| {
                let all = ["italic", "strike", "underline", "code", "code--LpaW+ak5"];
                blocks(a(), n, |i| match i {
                    3 => after(
                        0x86,
                        i,
                        mark(
                            "link",
                            r#"{"href":"a","target":"b","rel":"c","class":"d","title":"e"}"#,
                        ),
                    ),
                    4..9 => after(0x86, i, mark(all[i as usize - 4], "{}")),
                    _ if i % 2 == 0 => after(0x84, i, string("a")),
                    _ => after(0x86, i, mark("bold", "{}")),
                })
            }),
        ),
        (
            "the longest link on many runs",
            Box::new(move |n| {
                let link = format!(r#"{{"href":"{}"}}"#, "a".repeat(4_096));
                blocks(a(), n, |i| match i {
                    3 => after(0x86, i, mark("link", &link)),
                    _ if i % 2 == 0 => after(0x84, i, string("a")),
                    _ => after(0x86, i, mark("bold", "{}")),
                })
            }),
        ),
        (
            "many of the longest links",
            Box::new(move |n| {
                let link = format!(r#"{{"href":"{}"}}"#, "a".repeat(4_096));
                blocks(a(), n / 1_000, |i| match i % 2 {
                    0 => after(0x84, i, string("a")),
                    _ => after(0x86, i, mark("link", &link)),
                })
            }),
        ),
        (
            "links full of escapes",
            Box::new(move |n| {
                let link = format!(r#"{{"href":"{}"}}"#, "\\u017e".repeat(4_096));
                blocks(a(), n / 1_000, |i| match i % 2 {
                    0 => after(0x84, i, string("a")),
                    _ => after(0x86, i, mark("link", &link)),
                })
            }),
        ),
        ("one long text", Box::new(long_text("a"))),
        ("a long text of two-byte letters", Box::new(long_text("ž"))),
        ("a long text of emoji", Box::new(long_text("🙂"))),
        ("control characters", Box::new(long_text("\0"))),
        (
            "deleted ranges",
            Box::new(|n| {
                // More would take minutes: the time grows with the square (KI-9).
                let n = n.min(20_000);
                let letters = typed(&"a".repeat(3 * n + 3));
                let mut out = update(0, &[text_block(), vec![letters]].concat(), None);
                out.pop();
                out.extend([vec![1, 1], number(n as u64)].concat());
                out.extend((0..n as u64).flat_map(|i| [number(3 * i + 2), vec![1]].concat()));
                out
            }),
        ),
        (
            "one element from each of many clients",
            // The time grows with the square here too.
            Box::new(|n| {
                let clients: Vec<_> = (1..=n.min(30_000) as u64).map(|c| (c, 0)).collect();
                listed(&clients, &[])
            }),
        ),
    ];
    let typing = |n: usize| -> Vec<Vec<u8>> {
        let first = update(0, &[text_block(), vec![typed("a")]].concat(), None);
        let more = (3..3 + n as u64).map(|i| update(i, &[after(0x84, i, string("a"))], None));
        std::iter::once(first).chain(more).collect()
    };
    let mut all: Vec<Shape> = Vec::new();
    for (name, shape) in one {
        all.push((name, Box::new(move |n| vec![shape(n)])));
    }
    all.push(("typing, one update per character", Box::new(typing)));
    all.push((
        "typing, last character first",
        Box::new(move |n| {
            let mut updates = typing(n);
            updates.reverse();
            updates
        }),
    ));
    all.push((
        "characters inserted in a long text",
        Box::new(|n| cuts(n.min(20_000), 4, |_| string("b"))),
    ));
    all.push((
        "marks inserted in a long text",
        Box::new(|n| cuts(n.min(20_000), 6, |_| mark("bold", "{}"))),
    ));
    all
}

fn attribute_values(count: usize, values: Vec<u8>) -> Vec<u8> {
    let block = [
        vec![0x28, 0, 1, 0],
        string("a"),
        number(count as u64),
        values,
    ]
    .concat();
    update(0, &[under_root(FIELD), block], None)
}

#[test]
fn an_operation_over_the_contract_limit_is_refused() {
    let bytes = vec![0; MAX_OPERATION_BYTES + 1];
    let none = Seen::new();
    let refused = Replica::default().receive([op("A", 2, &none, &bytes)]);
    assert_eq!(refused, Err(NoteError::TooLarge(bytes.len())));
}

#[test]
fn a_pasted_text_of_the_largest_operation_size_is_accepted() {
    let text = "ž".repeat(MAX_OPERATION_BYTES / 2 - 100);
    let bytes = Writer::new(1).paragraph(0, "A", &text);
    assert!(bytes.len() > MAX_OPERATION_BYTES - 200);
    let none = Seen::new();
    let mut replica = Replica::default();
    replica.receive([op("A", 1, &none, &bytes)]).unwrap();
    assert_eq!(text_of(replica.note()).len(), text.len());
}

/// A long log in one code block, then edited all over: the pieces between the edits belong together
/// but are not neighbours, so nothing is joined and it must not be charged for.
#[test]
fn many_edits_inside_one_long_text_are_accepted() {
    let w = Writer::new(1);
    let mut updates = vec![w.paragraph(0, "A", &"a line of a log\n".repeat(60_000))];
    for i in 0..500 {
        updates.push(w.edit(|root, txn| {
            let node = root.get(txn, 0).unwrap().into_xml_element().unwrap();
            let node = node.get(txn, 0).unwrap().into_xml_text().unwrap();
            let bold = [("bold".into(), Any::Map(Default::default()))];
            match i % 2 {
                0 => node.insert(txn, 1_900 * i, "x"),
                _ => node.format(txn, 1_900 * i, 5, bold.into()),
            }
        }));
    }
    let note = load(&updates);
    load(&[note.state().to_vec()]);
}

/// The same pieces, but what should sit between them was collected before it arrives here.
#[test]
fn pieces_are_charged_when_nothing_is_between_them() {
    let n = 40_000_u64;
    let pieces = blocks([text_block(), vec![typed("a")]].concat(), n as usize, |i| {
        after(0x84, i, string("a"))
    });
    let between = (3..n).flat_map(|i| {
        [
            vec![0xc4, 1],
            number(i - 1),
            vec![1],
            number(i),
            string("b"),
        ]
        .concat()
    });
    let mut both = vec![2];
    both.extend(&pieces[1..pieces.len() - 1]);
    both.extend([number(n - 3), vec![2, 0]].concat());
    both.extend(between);
    both.push(0);
    let collected = [vec![1, 1, 2, 0, 0], number(n - 3), vec![0]].concat();
    let result = Note::load([collected.as_slice(), &both]).err();
    assert_eq!(result, Some(NoteError::TooMuchMemory));
}

#[test]
fn the_deepest_allowed_note_can_be_used_and_deleted() {
    let mut blocks = vec![under_root(FIELD)];
    blocks.extend((0..MAX_DEPTH as u64 - 1).map(under));
    let mut note = load(&[update(0, &blocks, None)]);
    assert_eq!(note.blocks().unwrap().len(), MAX_DEPTH);
    note.apply([[0, 1, 1, 1, 0, 1].as_slice()]).unwrap();
    assert_eq!(note.content(), Ok(json!([])));
    blocks.push(under(MAX_DEPTH as u64 - 1));
    let deeper = update(0, &blocks, None);
    assert!(matches!(
        Note::load([deeper.as_slice()]),
        Err(NoteError::TooDeep)
    ));
}

/// Well-formed but arbitrary updates of three clients, in sets of one to three. Clients can repeat,
/// ids can be anything near. `TABULA_NOTES_ROUNDS` sets the number of sets.
#[test]
fn arbitrary_well_formed_updates_never_end_the_process() {
    let test = "arbitrary_well_formed_updates_never_end_the_process";
    in_children(test, &["seed 1", "seed 2"], |case| {
        let rounds = std::env::var("TABULA_NOTES_ROUNDS").map_or(20_000, |n| n.parse().unwrap());
        let mut seed = 0x9e37_79b9_u32 ^ (case as u32 + 1);
        let mut random = move |n: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            u64::from(seed) % n
        };
        let w = Writer::new(9);
        let small = w.paragraph(0, "A", "kept");
        let (mut accepted, mut refused, mut twice, mut panicked) = (0, 0, 0, 0);
        for _ in 0..rounds {
            let mut next = [0_u64; 3];
            // Kind and last id of what was made so far, to find places where new content fits.
            let mut made: Vec<(u8, Vec<u8>)> = Vec::new();
            let updates: Vec<Vec<u8>> = (0..=random(3))
                .map(|_| {
                    let sections = 1 + random(3);
                    let mut out = number(sections);
                    let first = random(3);
                    for i in 0..sections {
                        // One in ten may repeat.
                        let client = if random(10) == 0 {
                            random(3)
                        } else {
                            (first + i) % 3
                        } as usize;
                        let blocks = 1 + random(4);
                        out.extend(
                            [number(blocks), vec![client as u8 + 1], number(next[client])].concat(),
                        );
                        for _ in 0..blocks {
                            let mut id = || {
                                let other = random(3);
                                vec![other as u8 + 1, random(next[other as usize] + 1) as u8]
                            };
                            let (left, right) = (id(), id());
                            let (info, place) = match random(5) {
                                0 => (0, [vec![1], string(FIELD)].concat()),
                                1 => (0, [vec![0], left].concat()),
                                2 => (0x80, left),
                                3 => (0x40, right),
                                _ => (0xc0, [left, right].concat()),
                            };
                            let choice = random(6);
                            let (kind, content) = match choice {
                                0 | 1 => (7, [vec![3], string("callout")].concat()),
                                2 => (7, vec![6]),
                                3 => (4, string("ab")),
                                4 => (6, mark("bold", "{}")),
                                _ => (8, vec![1, 120]),
                            };
                            // Most go where the editor would put them: into a fitting
                            // parent, or after a block of the same kind.
                            let class = [0, 0, 1, 2, 2, 3][choice as usize];
                            let parent = [0, 0, 1, 0][class as usize];
                            let mut pick = |class: u8| {
                                let fitting: Vec<_> =
                                    made.iter().filter(|m| m.0 == class).collect();
                                let n = random(fitting.len().max(1) as u64) as usize;
                                fitting.get(n).map(|m| m.1.clone())
                            };
                            let (beside, within) = (pick(class), pick(parent));
                            let (info, place) = match (random(24), beside, within) {
                                (0, ..) => (info, place),
                                (1..12, Some(id), _) => (0x80, id),
                                (_, _, Some(id)) if class == 3 => {
                                    (0x20, [vec![0], id, string("kind")].concat())
                                }
                                (_, _, Some(id)) => (0, [vec![0], id].concat()),
                                _ => (0, [vec![1], string(FIELD)].concat()),
                            };
                            let last = next[client] + u64::from(kind == 4);
                            made.push((class, vec![client as u8 + 1, last as u8]));
                            out.push(info | kind);
                            out.extend([place, content].concat());
                            next[client] += if kind == 4 { 2 } else { 1 };
                        }
                    }
                    if random(2) == 0 {
                        out.push(0);
                    } else {
                        out.extend([1, random(3) as u8 + 1, 1, random(6) as u8, 1]);
                    }
                    out
                })
                .collect();
            match Note::load(updates.iter().map(Vec::as_slice)) {
                Ok(mut note) => {
                    accepted += 1;
                    note.blocks().unwrap();
                    // An accepted note takes later edits, also after it was closed (KI-7).
                    let mut reopened = load(&[note.state().to_vec()]);
                    for note in [&mut note, &mut reopened] {
                        note.apply([[0, 0].as_slice()]).expect("an empty edit");
                        note.apply([small.as_slice()]).expect("an edit");
                        assert!(text_of(note).contains("kept"));
                    }
                }
                Err(NoteError::Panicked) => panicked += 1,
                Err(error) => {
                    twice += usize::from(error == malformed_twice());
                    refused += 1;
                }
            }
        }
        println!(
            "peak - accepted {accepted}, refused {refused} ({twice} with a repeated client), panicked {panicked}"
        );
        assert_eq!(panicked, 0);
        assert!(accepted >= rounds / 200 && twice > 0);
    });
}

/// Random bytes, every truncation of a real note, and damaged real notes. Each accepted input must
/// also survive being read, written out, reopened and edited further.
#[test]
fn damaged_and_random_updates_never_crash() {
    let recording = include_bytes!("../tests/fixtures/editor-seed-3.yjs");
    let mut rest = recording.as_slice();
    let mut updates = Vec::new();
    while let Some((len, tail)) = rest.split_first_chunk::<4>() {
        let (frame, tail) = tail.split_at(u32::from_le_bytes(*len) as usize);
        updates.push(frame);
        rest = tail;
    }
    let whole = Note::load(updates[1..].iter().copied())
        .unwrap()
        .state()
        .to_vec();
    let w = Writer::new(7);
    let base = load(&[w.paragraph(0, "id", "šťastie 🙂 text")]);
    let next = w.paragraph(1, "id", "🙂 text");
    let mut seed = 0x9e37_79b9_u32;
    let mut random = move |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize % n
    };
    let mut counts = BTreeMap::from([("accepted", 0), ("refused", 0), ("panicked", 0)]);
    let mut attempt = |start: &Note, bytes: &[u8]| {
        let mut note = load(&[start.state().to_vec()]);
        let outcome = match note.apply([bytes]) {
            Ok(()) => {
                note.blocks().unwrap();
                load(&[note.state().to_vec()]);
                "accepted"
            }
            Err(error) => {
                assert_eq!(note.clock(), start.clock());
                if error == NoteError::Panicked {
                    "panicked"
                } else {
                    "refused"
                }
            }
        };
        note.apply([[0, 0].as_slice()]).unwrap();
        *counts.get_mut(outcome).unwrap() += 1;
    };
    let empty = Note::new();
    for end in (0..whole.len()).step_by(7) {
        attempt(&empty, &whole[..end]);
    }
    for round in 0..60_000 {
        if round % 3 == 0 {
            let bytes: Vec<u8> = (0..random(60)).map(|_| random(256) as u8).collect();
            attempt(&base, &bytes);
            continue;
        }
        // One in thirty damages a whole note, which is much slower.
        let (start, source) = if round % 30 == 1 {
            (&empty, &whole)
        } else {
            (&base, &next)
        };
        let mut bytes = source.clone();
        for _ in 0..=random(3) {
            let at = random(bytes.len());
            match random(4) {
                0 => bytes[at] = random(256) as u8,
                1 => bytes[at] ^= 1 << random(8),
                2 => bytes.truncate(at.max(1)),
                _ => bytes.insert(at, random(256) as u8),
            }
        }
        attempt(start, &bytes);
    }
    println!("{counts:?}");
    assert_eq!(counts["panicked"], 0, "{counts:?}");
    assert!(
        counts["accepted"] > 100 && counts["refused"] > 1_000,
        "{counts:?}"
    );
}

/// The text of the block at this place.
fn text_at(root: &yrs::XmlFragmentRef, txn: &TransactionMut, index: u32) -> yrs::XmlTextRef {
    match root.get(txn, index) {
        Some(XmlOut::Element(block)) => match block.get(txn, 0) {
            Some(XmlOut::Text(text)) => text,
            _ => panic!("no text"),
        },
        _ => panic!("no block"),
    }
}

#[test]
fn text_typed_into_a_block_that_the_other_side_moved_is_offered_back() {
    let (a, b) = (Writer::new(1), Writer::new(2));
    let base = [
        a.paragraph(0, "P-1", "alpha"),
        a.paragraph(1, "P-2", "bravo"),
    ];
    base.iter().for_each(|update| b.receive(update));
    // A moves the first block to the end: it deletes it and writes a copy.
    let mut of_a = base.to_vec();
    of_a.push(a.edit(|root, txn| root.remove(txn, 0)));
    of_a.push(a.paragraph(1, "P-1", "alpha"));
    let mut of_b = base.to_vec();
    of_b.push(b.edit(|root, txn| text_at(root, txn, 0).insert(txn, 2, " SÚSTRAST 🙂 ")));
    let (note_a, note_b) = (load(&of_a), load(&of_b));
    let after = load(&[of_a, of_b].concat());
    assert_eq!(text_of(&after), "bravo\nalpha");
    let lost = lost_content(&note_a, &note_b, &after).unwrap();
    assert_eq!(lost.len(), 1, "{lost:?}");
    assert_eq!(lost[0].text, " SÚSTRAST 🙂 ");
    assert_eq!(lost[0].block_text, "al SÚSTRAST 🙂 pha");
    // The same whichever side asks.
    assert_eq!(lost_content(&note_b, &note_a, &after).unwrap(), lost);
}

#[test]
fn what_was_deleted_on_purpose_is_not_offered() {
    let (a, b) = (Writer::new(1), Writer::new(2));
    let base = a.paragraph(0, "P-1", "wrong sentence");
    b.receive(&base);
    let delete = a.edit(|root, txn| root.remove(txn, 0));
    let other = b.paragraph(1, "P-2", "more");
    let note_a = load(&[base.clone(), delete.clone()]);
    let note_b = load(&[base.clone(), other.clone()]);
    let after = load(&[base, delete, other]);
    assert_eq!(lost_content(&note_a, &note_b, &after).unwrap(), []);
}

#[test]
fn homework_inside_a_moved_block_is_offered_back() {
    let (a, b) = (Writer::new(1), Writer::new(2));
    let base = a.edit(|root, txn| {
        let callout = root.push_back(txn, XmlElementPrelim::empty("callout"));
        let inside = callout.push_back(txn, XmlElementPrelim::empty("paragraph"));
        inside.push_back(txn, XmlTextPrelim::new("inside"));
    });
    b.receive(&base);
    let delete = a.edit(|root, txn| root.remove(txn, 0));
    let homework = b.edit(|root, txn| {
        let Some(XmlOut::Element(callout)) = root.get(txn, 0) else {
            panic!("callout")
        };
        let block = callout.push_back(txn, XmlElementPrelim::empty("homeworkBlock"));
        block.insert_attribute(txn, "taskId", "T-1");
    });
    let note_a = load(&[base.clone(), delete.clone()]);
    let note_b = load(&[base.clone(), homework.clone()]);
    let after = load(&[base, delete, homework]);
    let lost = lost_content(&note_a, &note_b, &after).unwrap();
    assert_eq!(lost.len(), 1);
    assert_eq!(
        (lost[0].kind.as_str(), &lost[0].attrs["taskId"]),
        ("homeworkBlock", &json!("T-1"))
    );
}

#[test]
fn a_snapshot_closes_a_gap_in_a_loaded_note() {
    let (a, b) = (Writer::new(1), Writer::new(2));
    let ops: Vec<_> = (0..3)
        .map(|i| a.paragraph(i, "x", &format!("a{i}")))
        .collect();
    ops.iter().for_each(|update| b.receive(update));
    let late = b.paragraph(3, "y", "late");
    let (none, saw) = (Seen::new(), seen(&[("A", 3)]));
    // The second operation of A is missing, so what builds on it waits.
    let mut replica = Replica::open(
        None,
        [
            op("A", 1, &none, &ops[0]),
            op("A", 3, &none, &ops[2]),
            op("B", 1, &saw, &late),
        ],
    )
    .unwrap();
    assert_eq!(replica.waiting(), 2);
    assert_eq!(text_of(replica.note()), "a0");
    let whole = Replica::open(
        None,
        (1..)
            .zip(&ops[..2])
            .map(|(n, bytes)| op("A", n, &none, bytes)),
    )
    .unwrap();
    let snapshot = whole.snapshot().unwrap();
    let ready = replica.merge_snapshot(&snapshot).unwrap();
    assert_eq!(ready, [("A".to_owned(), 3), ("B".to_owned(), 1)]);
    assert!(replica.is_complete());
    assert_eq!(text_of(replica.note()), "a0\na1\na2\nlate");
    assert_eq!(replica.covers(), &seen(&[("A", 3), ("B", 1)]));
    // Again: nothing new.
    assert_eq!(replica.merge_snapshot(&snapshot).unwrap(), []);
    assert_eq!(replica.covers(), &seen(&[("A", 3), ("B", 1)]));
}

#[test]
fn an_operation_that_lists_its_own_device_is_refused_and_an_empty_one_taken() {
    let own = seen(&[("A", 1)]);
    let mut replica = Replica::default();
    assert!(replica.receive([op("A", 2, &own, &[0, 0])]).is_err());
    let none = Seen::new();
    let ready = replica.receive([op("A", 1, &none, &[0, 0])]).unwrap();
    assert_eq!(ready.len(), 1);
}

#[test]
fn news_is_what_was_not_listed_yet_in_portions() {
    let covers = seen(&[("A", 9), ("B", 4), ("C", 2)]);
    assert_eq!(news("A", &covers, []), [seen(&[("B", 4), ("C", 2)])]);
    let first = seen(&[("B", 3), ("C", 2)]);
    assert_eq!(news("A", &covers, [&first]), [seen(&[("B", 4)])]);
    let second = seen(&[("B", 4)]);
    assert_eq!(news("A", &covers, [&first, &second]), [Seen::new()]);
    // 300 devices: every restore makes a new one (KI-12).
    let many: Seen = (0..300).map(|n| (format!("D{n}"), 1)).collect();
    let portions = news("A", &many, []);
    assert_eq!(portions.len(), 5);
    assert!(portions.iter().all(|portion| portion.len() <= MAX_DEVICES));
    assert_eq!(portions.into_iter().flatten().collect::<Seen>(), many);
}

/// Each new device has seen all before it and says so through the short lists only (KI-12).
#[test]
fn a_note_with_hundreds_of_devices_takes_every_edit() {
    let writer = Writer::new(1);
    let mut stored: Vec<(String, u64, Seen, Vec<u8>)> = Vec::new();
    let mut covers = Seen::new();
    for n in 0..300_u32 {
        let device = format!("D{n:03}");
        let portions = news(&device, &covers, []);
        let last = portions.len();
        for (i, portion) in portions.into_iter().enumerate() {
            let bytes = if i + 1 == last {
                writer.paragraph(n, "x", "t")
            } else {
                vec![0, 0]
            };
            stored.push((device.clone(), i as u64 + 1, portion, bytes));
        }
        covers.insert(device, last as u64);
    }
    // In the worst order.
    let ops = stored.iter().rev().map(|(d, n, s, b)| op(d, *n, s, b));
    let replica = Replica::open(None, ops).unwrap();
    assert!(replica.is_complete());
    assert_eq!(replica.note().blocks().unwrap().len(), 300);
}

#[test]
fn a_newer_note_can_be_read_but_not_loaded() {
    let w = Writer::new(1);
    let ops = [
        w.paragraph(0, "A", "known"),
        w.edit(|root, txn| {
            let node = root.push_back(txn, XmlElementPrelim::empty("hologram"));
            node.insert_attribute(txn, "depth", "3");
            node.push_back(txn, XmlTextPrelim::new("from the future"));
        }),
    ];
    let updates = || ops.iter().map(Vec::as_slice);
    assert!(matches!(
        Note::load(updates()),
        Err(NoteError::Unsupported(_))
    ));
    let note = Note::load_to_read(updates()).unwrap();
    assert_eq!(note.blocks().unwrap()[1].kind, "hologram");
    assert_eq!(text_of(&note), "known\nfrom the future");
    // What protects the library is checked all the same.
    assert!(Note::load_to_read([&[1_u8, 2, 3][..]]).is_err());
}

#[test]
fn every_block_and_mark_of_the_specification_is_accepted() {
    let w = Writer::new(1);
    let mut ops: Vec<_> = check::allowed::ELEMENTS
        .iter()
        .map(|(kind, attributes)| {
            w.edit(|root, txn| {
                let node = root.push_back(txn, XmlElementPrelim::empty(*kind));
                let common = check::allowed::ANY.iter();
                let common = common.filter(|_| attributes.contains(&"blockId"));
                for name in attributes.iter().chain(common) {
                    node.insert_attribute(txn, *name, "x");
                }
            })
        })
        .collect();
    ops.push(w.edit(|root, txn| {
        let node = root.push_back(txn, XmlElementPrelim::empty("paragraph"));
        let text = node.push_back(txn, XmlTextPrelim::new("marked"));
        for (name, attributes) in check::allowed::MARKS {
            let value = attributes
                .iter()
                .map(|name| ((*name).to_owned(), Any::from("x")));
            let value = Any::from(value.collect::<std::collections::HashMap<_, _>>());
            text.format(txn, 0, 3, [((*name).into(), value)].into());
        }
    }));
    let count = check::allowed::ELEMENTS.len() + 1;
    assert_eq!(load(&ops).blocks().unwrap().len(), count);
}

/// Reads the tables of docs/specs/EDITOR_SCHEMA.md.
#[test]
fn the_list_is_the_specification() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/specs/EDITOR_SCHEMA.md"
    );
    let file = std::fs::read_to_string(path).unwrap();
    let table = |name: &str| -> Vec<Vec<String>> {
        let (_, rest) = file.split_once(&format!("<!-- schema:{name} -->")).unwrap();
        let (table, _) = rest
            .split_once(&format!("<!-- /schema:{name} -->"))
            .unwrap();
        let rows = table.trim().lines().skip(2);
        rows.map(|row| {
            let row = row.replace("\\|", " ");
            row.split('|').map(|cell| cell.trim().to_owned()).collect()
        })
        .collect()
    };
    // `name:type?` between backticks
    let names = |cell: &str| -> Vec<String> {
        let quoted = cell.split('`').skip(1).step_by(2);
        quoted
            .map(|name| name.split(':').next().unwrap().to_owned())
            .collect()
    };
    let sorted = |mut list: Vec<(String, Vec<String>)>| {
        list.iter_mut()
            .for_each(|(_, attributes)| attributes.sort());
        list.sort();
        list
    };
    let listed = |list: &[(&str, &[&str])]| {
        let entry = |(name, attributes): &(&str, &[&str])| {
            let attributes = attributes.iter().map(|name| (*name).to_owned()).collect();
            ((*name).to_owned(), attributes)
        };
        sorted(list.iter().map(entry).collect())
    };
    let nodes = table("nodes").into_iter().map(|row| {
        let mut attributes = names(&row[4]);
        if row[4].contains("+B") {
            attributes.push("blockId".to_owned());
        }
        (names(&row[1]).remove(0), attributes)
    });
    let nodes = nodes
        .filter(|(name, _)| name != "doc" && name != "text")
        .collect();
    assert_eq!(listed(check::allowed::ELEMENTS), sorted(nodes));
    let marks = table("marks").into_iter();
    let marks = marks
        .map(|row| (names(&row[1]).remove(0), names(&row[2])))
        .collect();
    assert_eq!(listed(check::allowed::MARKS), sorted(marks));
    // The four attributes of every block.
    let common = file.split_once("**`+B`** in the column").unwrap().1;
    let mut common = names(common.lines().next().unwrap().split_once(':').unwrap().1);
    common.sort();
    let mut own = [&["blockId", check::allowed::SOURCES], check::allowed::ANY].concat();
    own.sort_unstable();
    assert_eq!(own, common);
}

#[test]
fn the_text_of_operations_that_cannot_be_applied() {
    fn texts(operations: &[&[u8]]) -> Vec<String> {
        text_of_operations(operations.iter().copied())
    }
    let w = Writer::new(1);
    w.paragraph(0, "A", "first");
    let second = w.paragraph(1, "B", "druhá veta 🙂");
    assert!(is_update(&second));
    assert_eq!(texts(&[&second]), ["druhá veta 🙂"]);
    let more = w.edit(|root, txn| {
        let text = text_at(root, txn, 1);
        text.insert(txn, 0, "ab");
        text.insert(txn, 2, "cd");
        text.insert(txn, 0, "X");
    });
    assert_eq!(texts(&[&more]), ["Xabcd"], "as it reads");
    assert_eq!(texts(&[&[9, 9, 9]]), [""; 0]);
    assert!(!is_update(&[9, 9, 9]) && is_update(&[0, 0]));
    // One that cannot be read lies between two that can. Two equal paragraphs are two.
    let third = w.paragraph(2, "C", "áno");
    let fourth = w.paragraph(3, "D", "áno");
    assert_eq!(texts(&[&third, &[9, 9, 9], &fourth]), ["áno", "áno"]);
    // In two places in turn, with bold letters, and one paragraph deleted again.
    let mut turns = vec![w.paragraph(4, "E", "x"), w.paragraph(5, "F", "y")];
    for letter in ["1", "2", "2"] {
        for block in [4, 5] {
            turns.push(w.edit(|root, txn| {
                let text = text_at(root, txn, block);
                let end = text.len(txn);
                let bold = [("bold".into(), Any::from(true))].into();
                text.insert_with_attributes(txn, end, letter, bold);
            }));
        }
    }
    turns.push(w.edit(|root, txn| root.remove(txn, 5)));
    let turns: Vec<_> = turns.iter().map(Vec::as_slice).collect();
    assert_eq!(texts(&turns), ["x122"]);
}

/// Whatever one writer types, inserts and corrects in a paragraph, every edit an operation of its own: together they read
/// as the paragraph does.
#[test]
fn the_text_of_lost_operations_reads_as_it_was_written() {
    let mut seed = 0x9e37_79b9_u32;
    let mut random = move |n: u32| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed % n
    };
    let letters = ["a", "a", "á", "🙂", " ", "slovo", "mama 🙂 má"];
    for round in 0..300 {
        let w = Writer::new(1 + u64::from(random(9)));
        // Not among the lost ones.
        w.paragraph(0, "A", "");
        let mut operations = Vec::new();
        for _ in 0..60 {
            let operation = w.edit(|root, txn| {
                let node = text_at(root, txn, 0);
                // Places between whole characters.
                let whole = node.get_string(txn);
                let mut places = vec![0];
                for character in whole.chars() {
                    places.push(places[places.len() - 1] + character.len_utf16() as u32);
                }
                let last = places.len() as u32 - 1;
                if random(4) == 0 && last > 0 {
                    let from = random(last);
                    let to = (from + 1 + random(3)).min(last);
                    let (from, to) = (places[from as usize], places[to as usize]);
                    node.remove_range(txn, from, to - from);
                } else {
                    let place = if random(3) == 0 {
                        random(last + 1)
                    } else {
                        last
                    };
                    let what = letters[random(letters.len() as u32) as usize];
                    node.insert(txn, places[place as usize], what);
                }
            });
            operations.push(operation);
        }
        let root = w.0.get_or_insert_xml_fragment(FIELD);
        let txn = w.0.transact_mut();
        let expected = text_at(&root, &txn, 0).get_string(&txn);
        let found = text_of_operations(operations.iter().map(Vec::as_slice));
        if expected.trim().is_empty() {
            assert_eq!(found, [""; 0]);
        } else {
            assert_eq!(found, [expected], "round {round}");
        }
    }
}

/// Merged and repaired by the editor's own binding: `tests/fixtures/recovery.mjs`.
#[test]
fn what_the_editor_loses_in_a_merge_is_offered_back() {
    let cases: Value =
        serde_json::from_str(include_str!("../tests/fixtures/recovery.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let updates = |key: &str| -> Vec<Vec<u8>> {
            let list = case[key].as_array().unwrap().iter();
            let byte = |text: &[u8], at: usize| {
                u8::from_str_radix(std::str::from_utf8(&text[at..at + 2]).unwrap(), 16).unwrap()
            };
            list.map(|hex| {
                let text = hex.as_str().unwrap().as_bytes();
                (0..text.len())
                    .step_by(2)
                    .map(|at| byte(text, at))
                    .collect()
            })
            .collect()
        };
        let (a, b) = (updates("a"), updates("b"));
        let after = load(&[a.clone(), b.clone(), updates("repair")].concat());
        let lost = lost_content(&load(&a), &load(&b), &after).unwrap();
        let expected = case["lost"].as_array().unwrap();
        assert_eq!(
            lost.is_empty(),
            expected.is_empty(),
            "{}: {lost:?}",
            case["name"]
        );
        for mark in expected {
            let mark = mark.as_str().unwrap();
            let has = |item: &LostBlock| {
                item.text.contains(mark) || item.attrs.get("taskId") == Some(&json!(mark))
            };
            assert!(lost.iter().any(has), "{}: {lost:?}", case["name"]);
        }
    }
}

/// Review 2026-12-31, T6: every block that is nothing but a reference is offered back, also a drawing.
#[test]
fn every_reference_inside_a_moved_block_is_offered_back() {
    let mut missed = Vec::new();
    for (kind, attributes) in check::allowed::ELEMENTS {
        // Those whose only content is what an attribute names.
        let Some(name) = attributes.iter().find(|name| {
            (name.ends_with("Id") && **name != "blockId") || ["latex", "url"].contains(name)
        }) else {
            continue;
        };
        let (a, b) = (Writer::new(1), Writer::new(2));
        let base = a.edit(|root, txn| {
            root.push_back(txn, XmlElementPrelim::empty("callout"));
        });
        b.receive(&base);
        let delete = a.edit(|root, txn| root.remove(txn, 0));
        let add = b.edit(|root, txn| {
            let Some(XmlOut::Element(callout)) = root.get(txn, 0) else {
                panic!("callout")
            };
            let block = callout.push_back(txn, XmlElementPrelim::empty(*kind));
            block.insert_attribute(txn, *name, "X-1");
        });
        let after = load(&[base.clone(), delete.clone(), add.clone()]);
        let lost = lost_content(&load(&[base.clone(), delete]), &load(&[base, add]), &after);
        if lost.unwrap().is_empty() {
            missed.push(*kind);
        }
    }
    assert!(missed.is_empty(), "not offered: {missed:?}");
}

/// The editor says of an operation that it is no edit; that is believed only when it cannot be one.
#[test]
fn only_an_empty_paragraph_inside_a_block_is_filling() {
    let w = Writer::new(1);
    let table = w.edit(|root, txn| {
        let row = root.push_back(txn, XmlElementPrelim::empty("tableRow"));
        row.push_back(txn, XmlElementPrelim::empty("tableCell"));
        row.push_back(txn, XmlElementPrelim::empty("tableCell"));
    });
    assert!(!is_filling(&table), "a structural edit");
    let cell = |root: &yrs::XmlFragmentRef, txn: &TransactionMut, at: u32| {
        let Some(XmlOut::Element(row)) = root.get(txn, 0) else {
            panic!("no row")
        };
        let Some(XmlOut::Element(cell)) = row.get(txn, at) else {
            panic!("no cell")
        };
        cell
    };
    let fill = |at: u32, id: &str, text: Option<&str>| {
        w.edit(|root, txn| {
            let new = cell(root, txn, at).push_back(txn, XmlElementPrelim::empty("paragraph"));
            new.insert_attribute(txn, "blockId", id);
            if let Some(text) = text {
                new.push_back(txn, XmlTextPrelim::new(text));
            }
        })
    };
    assert!(is_filling(&fill(0, "A", None)));
    assert!(is_filling(&fill(1, "B", Some(""))));
    // In a cell that has one already it is an Enter of the student.
    assert!(!is_filling(&fill(1, "C", None)));
    let edits = [
        fill(0, "D", Some("x")),
        w.edit(|root, txn| cell(root, txn, 0).remove_range(txn, 1, 1)),
        w.edit(|root, txn| {
            let Some(XmlOut::Element(old)) = cell(root, txn, 0).get(txn, 0) else {
                panic!("no paragraph")
            };
            old.insert_attribute(txn, "blockId", "E");
        }),
        w.edit(|root, txn| {
            cell(root, txn, 0).insert_attribute(txn, "background", "red");
        }),
        w.edit(|root, txn| {
            root.push_back(txn, XmlElementPrelim::empty("paragraph"));
        }),
        w.edit(|root, txn| {
            cell(root, txn, 0).push_back(txn, XmlElementPrelim::empty("homeworkBlock"));
        }),
        vec![0, 0],
        vec![9, 9, 9],
    ];
    for (n, edit) in edits.iter().enumerate() {
        assert!(!is_filling(edit), "{n}");
    }
}

/// Re-review 2026-12-31, T11: what else an operation could hide behind "no edit".
#[test]
fn nothing_with_content_passes_as_filling() {
    let w = Writer::new(1);
    w.paragraph(0, "A", "first");
    w.edit(|root, txn| {
        root.push_back(txn, XmlElementPrelim::empty("heading"));
    });
    let block = |root: &yrs::XmlFragmentRef, txn: &TransactionMut, at: u32| {
        let Some(XmlOut::Element(block)) = root.get(txn, at) else {
            panic!("no block")
        };
        block
    };
    let edits = [
        // A move: the text is written again and the old block deleted.
        w.edit(|root, txn| {
            root.remove(txn, 0);
            let copy = root.push_back(txn, XmlElementPrelim::empty("paragraph"));
            copy.push_back(txn, XmlTextPrelim::new("first"));
        }),
        // An empty paragraph together with something else.
        w.edit(|root, txn| {
            block(root, txn, 0).push_back(txn, XmlElementPrelim::empty("paragraph"));
            block(root, txn, 1).push_back(txn, XmlTextPrelim::new("x"));
        }),
        w.edit(|root, txn| {
            let new = block(root, txn, 0).push_back(txn, XmlElementPrelim::empty("paragraph"));
            new.insert_attribute(txn, "textAlign", "right");
        }),
        w.edit(|root, txn| {
            let new = block(root, txn, 0).push_back(txn, XmlElementPrelim::empty("paragraph"));
            new.push_back(txn, XmlElementPrelim::empty("homeworkBlock"));
        }),
        w.edit(|root, txn| {
            block(root, txn, 1).insert_attribute(txn, "level", "2");
        }),
        // Only a deletion.
        w.edit(|root, txn| root.remove(txn, 0)),
    ];
    for (n, edit) in edits.iter().enumerate() {
        assert!(!is_filling(edit), "{n}");
    }
    let front = w.edit(|root, txn| {
        root.insert(txn, 0, XmlElementPrelim::empty("paragraph"));
    });
    println!(
        "an empty paragraph before the first block of the note: {}",
        is_filling(&front)
    );
}

/// An embed, a picture and a file with every attribute that a student sees.
fn embed_picture_and_file(w: &Writer) -> Vec<Vec<u8>> {
    let add = |kind: &'static str, attributes: Vec<(&'static str, Any)>| {
        w.edit(|root, txn| {
            let node = root.push_back(txn, XmlElementPrelim::empty(kind));
            for (name, value) in attributes {
                node.insert_attribute(txn, name, value);
            }
        })
    };
    vec![
        add(
            "embedBlock",
            vec![
                ("url", "https://example.org/skalar?a=1#b".into()),
                ("view", "frame".into()),
                ("height", Any::Number(yrs::Number::Float(160.0))),
                ("title", "Skalárny súčin".into()),
            ],
        ),
        add(
            "image",
            vec![("attachmentId", "X-1".into()), ("caption", "Obr. 3".into())],
        ),
        add(
            "fileAttachment",
            vec![
                ("attachmentId", "X-2".into()),
                ("width", Any::Number(yrs::Number::Float(50.0))),
            ],
        ),
        w.paragraph(3, "A", "text"),
        add("embedBlock", vec![("url", "https://example.com/".into())]),
    ]
}

#[test]
fn an_embed_and_a_caption_are_text_for_the_search() {
    let note = load(&embed_picture_and_file(&Writer::new(1)));
    let lines = [
        "Skalárny súčin",
        "https://example.org/skalar?a=1#b",
        "Obr. 3",
        "text",
        "https://example.com/",
    ];
    assert_eq!(text_of(&note), lines.join("\n"));
    let blocks = note.blocks().unwrap();
    assert_eq!(blocks[0].attrs["height"], json!(160));
    assert_eq!(blocks[2].attrs["width"], json!(50));
}

/// One device deletes a toggle while the other puts an embed and a picture into it.
#[test]
fn a_swallowed_embed_and_a_caption_are_offered_back() {
    let (a, b) = (Writer::new(1), Writer::new(2));
    let base = a.edit(|root, txn| {
        root.push_back(txn, XmlElementPrelim::empty("detailsContent"));
    });
    b.receive(&base);
    let delete = a.edit(|root, txn| root.remove(txn, 0));
    let add = b.edit(|root, txn| {
        let Some(XmlOut::Element(toggle)) = root.get(txn, 0) else {
            panic!("toggle")
        };
        let embed = toggle.push_back(txn, XmlElementPrelim::empty("embedBlock"));
        embed.insert_attribute(txn, "url", "https://example.org/");
        embed.insert_attribute(txn, "title", "Skalárny súčin");
        let image = toggle.push_back(txn, XmlElementPrelim::empty("image"));
        image.insert_attribute(txn, "attachmentId", "X-1");
        image.insert_attribute(txn, "caption", "Obr. 3");
    });
    let after = load(&[base.clone(), delete.clone(), add.clone()]);
    let lost = lost_content(&load(&[base.clone(), delete]), &load(&[base, add]), &after).unwrap();
    assert_eq!(lost.len(), 2, "{lost:?}");
    let has = |item: &LostBlock, name: &str, value: &str| assert_eq!(item.attrs[name], value);
    assert_eq!(lost[0].kind, "embedBlock");
    has(&lost[0], "url", "https://example.org/");
    has(&lost[0], "title", "Skalárny súčin");
    assert_eq!(lost[1].kind, "image");
    has(&lost[1], "caption", "Obr. 3");
}
