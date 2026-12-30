// SPDX-License-Identifier: AGPL-3.0-only
//! Replays updates recorded from Yjs in the real editor and compares with what Yjs itself showed
//! (ADR-0001, T12). Must stay green for every change of the yjs, y-tiptap or yrs version.
//!
//! File format: frames of `[u32 little-endian length][bytes]`. The first frame is Yjs's own view as
//! JSON (`content`, `clock`), the others are v1 updates in arrival order. Set
//! `TABULA_NOTES_FIXTURES` to replay a larger recording.

use std::path::PathBuf;

use serde_json::Value;
use tabula_notes::Note;

fn frames(mut bytes: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    while let Some((len, rest)) = bytes.split_first_chunk::<4>() {
        let (frame, rest) = rest.split_at(u32::from_le_bytes(*len) as usize);
        out.push(frame);
        bytes = rest;
    }
    out
}

/// The engines may cut one run of equally formatted text into different pieces.
fn join_runs(value: &Value) -> Value {
    let Some(nodes) = value.as_array() else {
        return value.clone();
    };
    let mut out: Vec<Value> = Vec::new();
    for node in nodes {
        match (out.last_mut(), node["text"].as_str()) {
            (Some(last), Some(text))
                if last["marks"] == node["marks"] && last["text"].is_string() =>
            {
                let joined = format!("{}{text}", last["text"].as_str().unwrap_or_default());
                last["text"] = joined.into();
            }
            _ => {
                let mut node = node.clone();
                if node["content"].is_array() {
                    node["content"] = join_runs(&node["content"]);
                }
                out.push(node);
            }
        }
    }
    Value::Array(out)
}

fn shuffle(items: &mut [&[u8]], seed: u32) {
    let mut state = seed.wrapping_mul(0x9e37_79b9) | 1;
    for i in (1..items.len()).rev() {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        items.swap(i, state as usize % (i + 1));
    }
}

fn assert_same(name: &str, how: &str, note: &Note, expected: &Value) {
    assert_eq!(
        note.clock().unwrap(),
        expected["clock"],
        "{name}, {how}: clock"
    );
    let content = note.content().unwrap();
    assert_eq!(
        join_runs(&content),
        join_runs(&expected["content"]),
        "{name}, {how}: content"
    );
}

#[test]
fn yrs_reads_recorded_notes_like_yjs() {
    let dir = std::env::var_os("TABULA_NOTES_FIXTURES").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures"),
        PathBuf::from,
    );
    let mut files = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "yjs") {
            continue;
        }
        files += 1;
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let bytes = std::fs::read(&path).unwrap();
        let frames = frames(&bytes);
        let expected: Value = serde_json::from_slice(frames[0]).unwrap();
        let updates = &frames[1..];

        let note = Note::load(updates.iter().copied()).unwrap();
        assert_same(&name, "in order", &note, &expected);

        // Every update twice and backwards, then again in portions of 50.
        let twice = updates.iter().rev().chain(updates.iter().rev()).copied();
        let mut mixed = Note::load(twice).unwrap();
        for chunk in updates.chunks(50) {
            mixed.apply(chunk.iter().copied()).unwrap();
        }
        assert_same(&name, "duplicated and reversed", &mixed, &expected);

        // Any arrival order must end in the same note with nothing left waiting. yrs 0.28.2 alone
        // fails this now and then: it keeps applicable blocks pending and hides their text.
        let shuffles = std::env::var("TABULA_NOTES_SHUFFLES").map_or(100, |n| n.parse().unwrap());
        for seed in 1..=shuffles {
            let mut order: Vec<&[u8]> = updates.to_vec();
            shuffle(&mut order, seed);
            let shuffled = Note::load(order).unwrap();
            assert_same(&name, &format!("shuffle {seed}"), &shuffled, &expected);
        }

        let reopened = Note::load([note.state()]).unwrap();
        assert_same(&name, "written out and reopened", &reopened, &expected);
    }
    assert!(files > 0, "no recordings found");
}
