// SPDX-License-Identifier: AGPL-3.0-only
//! Added by the review of N6: the pairs of `apps/desktop/tests/tables-review.test.ts` read with the real check. What both
//! versions had, or one of them typed, and the merge has not, must be offered back. `REVIEW_IN=<file>`: its random sessions.

use serde_json::Value;
use tabula_notes::{Note, lost_content};

#[test]
fn what_a_merge_of_tables_takes_away_is_offered_back() {
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/notes/tables/review.json"
    );
    let path = std::env::var("REVIEW_IN").unwrap_or_else(|_| fixture.to_owned());
    let cases: Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("fixture")).expect("JSON");
    let (mut asked, mut silent) = (0, Vec::new());
    for case in cases.as_array().expect("cases") {
        let name = &case["name"];
        let load = |key: &str| {
            let updates = case[key].as_array().expect("updates").iter();
            let updates: Vec<Vec<u8>> = updates
                .map(|update| decode(update.as_str().expect("base64")))
                .collect();
            Note::load(updates.iter().map(Vec::as_slice))
                .unwrap_or_else(|error| panic!("{name}: {error}"))
        };
        let after = load("updates");
        assert!(
            after.content().expect("content") == case["content"],
            "{name}: read differently"
        );
        let lost = lost_content(&load("a"), &load("b"), &after).expect("lost");
        for word in case["typed"].as_array().expect("words") {
            let word = word.as_str().expect("text");
            asked += 1;
            if !lost.iter().any(|item| item.text.contains(word)) {
                silent.push(format!("{word} in {name}"));
            }
        }
    }
    println!(
        "{asked} words gone from a merge, {} not offered",
        silent.len()
    );
    assert!(silent.is_empty(), "not offered:\n{}", silent.join("\n"));
}

/// Base64 as the editor writes it.
fn decode(text: &str) -> Vec<u8> {
    let value = |letter: u8| match letter {
        b'A'..=b'Z' => letter - b'A',
        b'a'..=b'z' => letter - b'a' + 26,
        b'0'..=b'9' => letter - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => panic!("not base64"),
    };
    let letters: Vec<u8> = text
        .bytes()
        .filter(|letter| *letter != b'=')
        .map(value)
        .collect();
    let mut bytes = Vec::new();
    for group in letters.chunks(4) {
        let bits = group
            .iter()
            .fold(0_u32, |bits, letter| (bits << 6) | u32::from(*letter))
            << (6 * (4 - group.len()));
        bytes.extend_from_slice(&bits.to_be_bytes()[1..group.len()]);
    }
    bytes
}
