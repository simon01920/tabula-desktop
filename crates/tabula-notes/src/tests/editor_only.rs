// SPDX-License-Identifier: AGPL-3.0-only
//! Only what the editor can write is accepted, and everything it can write is.

use super::*;
use crate::check::allowed;

/// Characters, elements or values that cut a text into pieces while a mark is on: ids 0 element,
/// 1 text, 2 a character, 3 the mark, then the pieces. In turn with characters.
fn cut_by(name: &str, json: &str, pieces: u64, info: u8, content: &[u8]) -> Vec<Vec<u8>> {
    let first = [
        text_block(),
        vec![typed("a"), after(0x86, 3, mark(name, json))],
    ]
    .concat();
    vec![blocks(first, pieces as usize, |i| match i % 2 {
        0 => after(info, i, content.to_vec()),
        _ => after(0x84, i, string("a")),
    })]
}

fn link(attribute: &str, length: usize) -> String {
    format!(r#"{{"{attribute}":"{}"}}"#, "x".repeat(length))
}

/// One attribute of an element of this kind; `value` is the encoded value.
fn set(element: &str, name: &str, value: Vec<u8>) -> Vec<Vec<u8>> {
    let element = [vec![7, 1], string(FIELD), vec![3], string(element)].concat();
    let value = [vec![0x28, 0, 1, 0], string(name), vec![1], value].concat();
    vec![update(0, &[element, value], None)]
}

fn text_value(length: usize) -> Vec<u8> {
    [vec![119], string(&"x".repeat(length))].concat()
}

fn list(count: usize, item: &[u8]) -> Vec<u8> {
    [vec![117], number(count as u64), item.repeat(count)].concat()
}

fn binary(length: usize) -> Vec<u8> {
    [vec![116], number(length as u64), vec![7; length]].concat()
}

type Case = (&'static str, Vec<Vec<u8>>);

/// The 119 kB update of the third review and its relatives.
fn marks_and_pieces() -> Vec<Case> {
    let zeros = format!("[{}0]", "0,".repeat(50_000));
    let element = [vec![3], string("p")].concat();
    let image = [vec![3], string("image")].concat();
    let hard_break = [vec![3], string("hardBreak")].concat();
    let many = |json: &str, info, content: &[u8]| cut_by("link", json, 6_000, info, content);
    let in_two = |mut updates: Vec<Vec<u8>>| {
        // The mark arrives last, from another client, right before the pieces.
        let place = vec![1, 1, 2, 0, 0xc6, 1, 2, 1, 3];
        updates.push([place, mark("link", &zeros), vec![0]].concat());
        updates
    };
    let names = blocks([text_block(), vec![typed("a")]].concat(), 4_000, |i| {
        after(0x86, i, mark(&format!("{i:x}"), "true"))
    });
    let hashes = blocks([text_block(), vec![typed("a")]].concat(), 4_000, |i| {
        after(0x86, i, mark(&format!("code--{i:08}"), "{}"))
    });
    vec![
        (
            "a mark of 100 kB, 3,000 pieces",
            many(&zeros, 0x87, &element),
        ),
        (
            "a link of 200,000 characters, 4,000 pieces",
            cut_by("link", &link("href", 200_000), 4_000, 0x87, &element),
        ),
        (
            "a link of 1,000 characters, 100,000 pieces",
            cut_by("link", &link("href", 1_000), 50_000, 0x87, &element),
        ),
        ("a bare string as a link", many("\"x\"", 0x84, &string("a"))),
        ("allowed elements inside a text", many("{}", 0x87, &image)),
        ("line breaks inside a text", many("{}", 0x87, &hard_break)),
        ("texts inside a text", many("{}", 0x87, &[6])),
        (
            "values inside a text",
            cut_by("bold", "{}", 1_000, 0x88, &[1, 126]),
        ),
        (
            "strings inside a text",
            cut_by("bold", "{}", 1_000, 0x88, &[1, 119, 1, b'a']),
        ),
        (
            "one element inside a text",
            cut_by("bold", "{}", 1, 0x87, &image),
        ),
        (
            "the big mark from another client",
            in_two(many("{}", 0x87, &image)),
        ),
        ("4,000 mark names", vec![names]),
        ("4,000 hashes of code marks", vec![hashes]),
        ("a list as a mark", many("[]", 0x84, &string("a"))),
        (
            "a list in a mark",
            many(r#"{"href":[1]}"#, 0x84, &string("a")),
        ),
        (
            "an object in a mark",
            many(r#"{"href":{}}"#, 0x84, &string("a")),
        ),
        (
            "an unknown attribute of a mark",
            many(r#"{"on":1}"#, 0x84, &string("a")),
        ),
        (
            "an attribute of another mark",
            cut_by("bold", &link("href", 1), 4, 0x84, &string("a")),
        ),
        (
            "a link one character too long",
            cut_by("link", &link("href", 4_097), 4, 0x84, &string("a")),
        ),
        (
            "a link title one character too long",
            cut_by("link", &link("title", 4_097), 4, 0x84, &string("a")),
        ),
        (
            "a link padded with spaces",
            cut_by(
                "link",
                &format!("{{{}}}", " ".repeat(200_000)),
                4,
                0x84,
                &string("a"),
            ),
        ),
        ("a mark that is not JSON", many("{", 0x84, &string("a"))),
        (
            "a mark in an element",
            vec![update(
                0,
                &[
                    under_root(FIELD),
                    [vec![6, 0, 1, 0], mark("bold", "{}")].concat(),
                ],
                None,
            )],
        ),
        (
            "a mark in the root",
            vec![update(
                0,
                &[[vec![6, 1], string(FIELD), mark("bold", "{}")].concat()],
                None,
            )],
        ),
    ]
}

/// The 8 MB binary value of the third review and its relatives.
fn values() -> Vec<Case> {
    let kind = |value| set("callout", "kind", value);
    let block = |info: u8, content: Vec<u8>| {
        vec![update(
            0,
            &[under_root(FIELD), [vec![info, 0, 1, 0], content].concat()],
            None,
        )]
    };
    vec![
        ("binary, 8 MB", kind(binary(8_388_000))),
        ("binary, 2 MB", kind(binary(2_000_000))),
        ("binary, one byte", kind(binary(1))),
        ("binary, empty", kind(binary(0))),
        (
            "binary in a list",
            set("tableCell", "colwidth", list(10, &binary(1_000))),
        ),
        (
            "binary in an object",
            kind([vec![118, 1, 1, b'a'], binary(1_000)].concat()),
        ),
        (
            "binary as an identifier",
            set("paragraph", "blockId", binary(16)),
        ),
        ("binary beside allowed values", {
            let block = [vec![0x28, 0, 1, 0], string("kind"), vec![2, 120], binary(9)].concat();
            vec![update(0, &[under_root(FIELD), block], None)]
        }),
        ("binary content", block(3, binary(1_000)[1..].to_vec())),
        ("binary content as an attribute", {
            block(0x23, [string("kind"), binary(1_000)[1..].to_vec()].concat())
        }),
        ("embedded content", block(5, string("{}"))),
        ("JSON content", block(2, [vec![1], string("1")].concat())),
        ("a string one character too long", kind(text_value(4_097))),
        ("a string of 8 MB", kind(text_value(8_000_000))),
        ("a list of widths, one too long", {
            set("tableCell", "colwidth", list(1_001, &[125, 1]))
        }),
        (
            "a list of strings",
            set("tableCell", "colwidth", list(2, &[119, 1, b'a'])),
        ),
        (
            "a list of lists",
            set("tableCell", "colwidth", list(2, &[117, 0])),
        ),
        (
            "a list of nulls",
            set("tableCell", "colwidth", list(100_000, &[126])),
        ),
        (
            "a list in another attribute",
            set("tableCell", "align", list(2, &[125, 1])),
        ),
        (
            "a column on a row",
            set("tableRow", "column", text_value(36)),
        ),
        (
            "several columns",
            set("tableCell", "column", strings(1, ID)),
        ),
        ("an object", kind(vec![118, 0])),
        ("null", kind(vec![126])),
        ("undefined", kind(vec![127])),
        ("a big integer", kind([vec![122], vec![0; 8]].concat())),
        ("an unknown attribute", set("callout", "a", vec![120])),
        (
            "an attribute of another element",
            set("paragraph", "level", vec![125, 1]),
        ),
        (
            "an attribute name of 1 MB",
            set("callout", &"n".repeat(1_000_000), vec![120]),
        ),
    ]
}

/// Names and places.
fn places() -> Vec<Case> {
    let one = |block: Vec<u8>| vec![update(0, &[block], None)];
    let inside = |info: u8, content: Vec<u8>| {
        vec![update(
            0,
            &[under_root(FIELD), [vec![info, 0, 1, 0], content].concat()],
            None,
        )]
    };
    let at_root = |kind: u8, content: Vec<u8>| [vec![kind, 1], string(FIELD), content].concat();
    vec![
        (
            "an unknown element",
            one(at_root(7, [vec![3], string("script")].concat())),
        ),
        ("an element without a name", one(at_root(7, vec![3, 0]))),
        ("an element name of 1 MB", {
            one(at_root(
                7,
                [vec![3], string(&"n".repeat(1_000_000))].concat(),
            ))
        }),
        (
            "a name in another case",
            one(at_root(7, [vec![3], string("Table")].concat())),
        ),
        ("a text in the root", one(at_root(7, vec![6]))),
        ("characters in the root", one(at_root(4, string("a")))),
        ("a value in the root", one(at_root(8, vec![1, 120]))),
        ("an attribute of the root", {
            one([
                vec![0x28, 1],
                string(FIELD),
                string("blockId"),
                vec![1, 120],
            ]
            .concat())
        }),
        ("characters in an element", inside(4, string("a"))),
        ("a value in an element", inside(8, vec![1, 120])),
        ("an element as an attribute", {
            inside(0x27, [string("kind"), vec![3], string("image")].concat())
        }),
        (
            "characters as an attribute",
            inside(0x24, [string("kind"), string("a")].concat()),
        ),
        ("an attribute of a text", {
            let value = [vec![0x28, 0, 1, 1], string("blockId"), vec![1, 120]].concat();
            vec![update(0, &[text_block(), vec![value]].concat(), None)]
        }),
        ("an element inside characters", {
            let element = [vec![7, 0, 1, 2, 3], string("image")].concat();
            vec![update(
                0,
                &[text_block(), vec![typed("a"), element]].concat(),
                None,
            )]
        }),
        // The place is only known from neighbours, and only once the second update is read.
        ("an element beside characters", {
            let element = [vec![1, 1, 2, 0, 0x87, 1, 2, 3], string("image"), vec![0]].concat();
            vec![
                update(0, &[text_block(), vec![typed("a")]].concat(), None),
                element,
            ]
        }),
    ]
}

#[test]
fn what_the_editor_never_writes_is_refused() {
    let cases = [marks_and_pieces(), values(), places()].concat();
    let names: Vec<&str> = cases.iter().map(|c| c.0).collect();
    in_children(
        "editor_only::what_the_editor_never_writes_is_refused",
        &names,
        |i| {
            let (name, updates) = &cases[i];
            assert!(attack(updates), "{name}: accepted");
            let error = Note::load(updates.iter().map(Vec::as_slice)).err();
            assert!(
                matches!(error, Some(NoteError::Unsupported(_))),
                "{name}: {error:?}"
            );
            assert!(error.unwrap().to_string().len() < 300, "{name}");
        },
    );
}

/// Otherwise the content that was checked need not be the content `yrs` uses.
#[test]
fn one_id_cannot_hold_two_kinds_of_content() {
    let first = |block: Vec<u8>| update(0, &[under_root(FIELD), block], None);
    let in_text = |blocks: &[Vec<u8>]| update(0, &[text_block(), blocks.to_vec()].concat(), None);
    let element = |name| [vec![7, 0, 1, 0, 3], string(name)].concat();
    for pair in [
        [first(element("table")), first(vec![7, 0, 1, 0, 6])],
        [first(element("table")), first(element("image"))],
        [
            in_text(&[typed("abc")]),
            in_text(&[[vec![6, 0, 1, 1], mark("bold", "{}")].concat()]),
        ],
        [
            in_text(&[typed("abc")]),
            in_text(&[
                typed("a"),
                after(0x87, 3, [vec![3], string("image")].concat()),
            ]),
        ],
    ] {
        for order in [[&pair[0], &pair[1]], [&pair[1], &pair[0]]] {
            let result = Note::load(order.map(Vec::as_slice)).err();
            assert_eq!(
                result,
                Some(NoteError::Decode("one id used twice".to_owned()))
            );
        }
    }
}

/// `count` copies of a string as an encoded list.
fn strings(count: usize, item: &str) -> Vec<u8> {
    list(count, &[vec![119], string(item)].concat())
}

const ID: &str = "6B0E6A3C-1B7D-4C52-9E0B-3C8D4A6F2E11";

#[test]
fn source_blocks_are_a_short_list_of_ids_and_nothing_else_is() {
    let sources = |value| set("paragraph", "sourceBlockIds", value);
    for value in [
        strings(1, ID),
        strings(64, &ID.to_lowercase()),
        list(0, &[]),
    ] {
        let note = load(&sources(value));
        assert!(note.blocks().unwrap()[0].attrs["sourceBlockIds"].is_array());
    }
    let mixed = |last: &[u8]| [vec![117, 2, 119], string(ID), last.to_vec()].concat();
    for (name, updates) in [
        ("65 ids", sources(strings(65, ID))),
        ("35 characters", sources(strings(1, &ID[1..]))),
        ("37 characters", sources(strings(1, &format!("{ID}1")))),
        ("36 other characters", sources(strings(1, &"x".repeat(36)))),
        ("numbers", sources(list(3, &[125, 1]))),
        ("a number after an id", sources(mixed(&[125, 1]))),
        ("a null after an id", sources(mixed(&[126]))),
        ("a list after an id", sources(mixed(&[117, 0]))),
        ("binary ids", sources(list(3, &binary(36)))),
        ("on alt", set("image", "alt", strings(1, ID))),
        ("on blockId", set("paragraph", "blockId", strings(1, ID))),
        ("on colwidth", set("tableCell", "colwidth", strings(1, ID))),
        ("empty, on alt", set("image", "alt", list(0, &[]))),
        (
            "on a line break",
            set("hardBreak", "sourceBlockIds", strings(1, ID)),
        ),
    ] {
        let error = Note::load(updates.iter().map(Vec::as_slice)).err();
        assert!(
            matches!(error, Some(NoteError::Unsupported(_))),
            "{name}: {error:?}"
        );
    }
}

#[test]
fn values_at_their_limits_are_accepted() {
    let a = string("a");
    for case in [
        set("image", "alt", text_value(4_096)),
        // Tiptap turns pasted "12" and "true" into a number and a boolean.
        set("image", "alt", vec![125, 12]),
        set("image", "alt", vec![120]),
        set("tableCell", "colwidth", list(1_000, &[125, 1])),
        // The name of its column (EDITOR_SCHEMA §2).
        set("tableCell", "column", text_value(36)),
        set("tableHeader", "column", text_value(36)),
        cut_by("link", &link("href", 4_096), 100, 0x84, &a),
        // Counted as JavaScript counts: 4,096 units, 12,288 bytes.
        cut_by(
            "link",
            &link("href", 0).replace("\"\"", &format!("\"{}\"", "東".repeat(4_096))),
            9,
            0x84,
            &a,
        ),
        cut_by("link", "null", 100, 0x84, &a),
    ] {
        load(&case).content().unwrap();
    }
}

/// `content` repeats a link for every piece of its text, so the product has a limit of its own.
#[test]
fn a_long_link_on_very_many_runs_is_refused() {
    let json = link("href", 4_096);
    let toggled = |runs: usize| {
        let first = [
            text_block(),
            vec![typed("a"), after(0x86, 3, mark("link", &json))],
        ]
        .concat();
        vec![blocks(first, 2 * runs, |i| match i % 2 {
            0 => after(0x84, i, string("a")),
            _ => after(
                0x86,
                i,
                mark("bold", if i % 4 == 1 { "{}" } else { "null" }),
            ),
        })]
    };
    // Every second run is bold as well.
    let most = MAX_MARKS / (400 + 100 + 4_096 + 200);
    load(&toggled(most)).content().unwrap();
    let more = Note::load(toggled(most + 1).iter().map(Vec::as_slice)).err();
    assert_eq!(more, Some(NoteError::TooMuchMemory));
}

/// The recording holds every node, mark and attribute of the editor's schema, written by the editor's
/// own binding; `tests/fixtures/editor-schema.mjs` makes it.
#[test]
fn everything_the_spike_can_write_is_allowed() {
    let recording = include_bytes!("../../tests/fixtures/editor-schema.yjs");
    let (len, rest) = recording.split_first_chunk::<4>().unwrap();
    let (expected, updates) = rest.split_at(u32::from_le_bytes(*len) as usize);
    let expected: Value = serde_json::from_slice(expected).unwrap();
    load(&[updates[4..].to_vec()]);

    // The spike's editor knows a part of the specification.
    let same = |list: &[(&str, &[&str])], known: &Value| {
        for (name, attributes) in known.as_object().unwrap() {
            let (_, listed) = list.iter().find(|entry| entry.0 == name).unwrap();
            for attribute in attributes.as_array().unwrap() {
                assert!(
                    listed.contains(&attribute.as_str().unwrap()),
                    "{name} {attribute}"
                );
            }
        }
    };
    same(allowed::ELEMENTS, &expected["nodes"]);
    same(allowed::MARKS, &expected["marks"]);

    // The spike is disposable; while it is here, the recording must match its schema.
    let spike = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spikes/editor-crdt");
    let read = |name| std::fs::read(spike.join(name));
    if let (Ok(editor), Ok(versions)) = (read("web/editor.js"), read("pnpm-lock.yaml")) {
        let bytes = editor.iter().chain(&versions).filter(|b| **b != b'\r');
        let hash = bytes.fold(0x811c_9dc5_u32, |hash, byte| {
            (hash ^ u32::from(*byte)).wrapping_mul(0x0100_0193)
        });
        assert_eq!(
            expected["sources"], hash,
            "the editor changed: run tests/fixtures/editor-schema.mjs and update `allowed`"
        );
    }
}

/// The check knows types and the length of a string. Ranges, unknown views and addresses are for the reader, who keeps the
/// value (EDITOR_SCHEMA.md §2.2 and §6).
#[test]
fn an_embed_has_four_attributes() {
    let places = [
        ("embedBlock", "url"),
        ("embedBlock", "view"),
        ("embedBlock", "height"),
        ("embedBlock", "title"),
        ("image", "caption"),
        ("fileAttachment", "width"),
    ];
    let text = |value: &str| [vec![119], string(value)].concat();
    let mut refused: Vec<(String, Vec<Vec<u8>>)> = Vec::new();
    for (kind, name) in places {
        load(&set(kind, name, text_value(4_096)));
        for (what, value) in [
            ("too long", text_value(4_097)),
            ("a list of numbers", list(2, &[125, 1])),
            ("a list of ids", strings(1, ID)),
            ("an empty list", list(0, &[])),
            ("an object", vec![118, 0]),
            ("null", vec![126]),
            ("undefined", vec![127]),
            ("binary", binary(4)),
        ] {
            refused.push((format!("{kind}.{name}: {what}"), set(kind, name, value)));
        }
    }
    for (kind, name) in [
        ("embedBlock", "html"),
        ("embedBlock", "src"),
        ("embedBlock", "width"),
        ("embedBlock", "caption"),
        ("image", "url"),
        ("fileAttachment", "caption"),
        ("fileAttachment", "url"),
        ("paragraph", "url"),
    ] {
        refused.push((format!("{kind}.{name}"), set(kind, name, text("x"))));
    }
    for (name, updates) in &refused {
        let error = Note::load(updates.iter().map(Vec::as_slice)).err();
        assert!(
            matches!(error, Some(NoteError::Unsupported(_))),
            "{name}: {error:?}"
        );
    }
    // Kept as they are, for the reader to handle.
    for (kind, name, value) in [
        ("embedBlock", "url", "javascript:alert(1)"),
        ("embedBlock", "url", "http://user:word@localhost/"),
        ("embedBlock", "url", "not an address"),
        ("embedBlock", "view", "hologram"),
        ("image", "caption", "a\nb"),
    ] {
        let note = load(&set(kind, name, text(value)));
        assert_eq!(note.blocks().unwrap()[0].attrs[name], value);
    }
    for (kind, name) in [("embedBlock", "height"), ("fileAttachment", "width")] {
        let note = load(&set(kind, name, vec![125, 0x41]));
        assert_eq!(note.blocks().unwrap()[0].attrs[name], -1);
    }
}
