// SPDX-License-Identifier: AGPL-3.0-only
//! Notes written by the app's own editor in random sessions over the note with every block. They are made and checked by
//! `apps/desktop/tests/interop.test.ts`; here the real check has to take them and read the same content.

use serde_json::Value;
use tabula_notes::{Note, is_update};

#[test]
fn what_the_editor_writes_is_accepted_and_read_as_it_shows_it() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/fixtures/notes");
    let mut count = 0;
    for file in std::fs::read_dir(folder).expect("tests/fixtures/notes") {
        let path = file.expect("entry").path();
        if path.extension().is_none_or(|kind| kind != "json") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("fixture");
        let fixture: Value = serde_json::from_str(&text).expect("JSON");
        let updates = fixture["updates"].as_array().expect("updates").iter();
        let updates: Vec<Vec<u8>> = updates
            .map(|update| decode(update.as_str().expect("base64")))
            .collect();
        assert!(updates.iter().all(|bytes| is_update(bytes)));
        let note = Note::load(updates.iter().map(Vec::as_slice));
        let note = note.unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        assert!(
            note.content().expect("content") == fixture["content"],
            "{}: read differently",
            path.display()
        );
        count += 1;
    }
    assert!(count >= 6, "{count} fixtures");
}

/// Base64 as the editor writes it; the crate itself needs none.
fn decode(text: &str) -> Vec<u8> {
    let value = |letter: u8| match letter {
        b'A'..=b'Z' => letter - b'A',
        b'a'..=b'z' => letter - b'a' + 26,
        b'0'..=b'9' => letter - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => panic!("not base64"),
    };
    let letters: Vec<u8> = text.bytes().filter(|letter| *letter != b'=').collect();
    let mut bytes = Vec::with_capacity(letters.len() * 3 / 4);
    for group in letters.chunks(4) {
        let bits = group
            .iter()
            .fold(0_u32, |bits, letter| bits << 6 | u32::from(value(*letter)))
            << (6 * (4 - group.len()));
        bytes.extend_from_slice(&bits.to_be_bytes()[1..group.len()]);
    }
    bytes
}
