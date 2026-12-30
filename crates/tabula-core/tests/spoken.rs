// SPDX-License-Identifier: MIT OR Apache-2.0
//! The fixtures of the text expansion for read-aloud (READ_ALOUD §10).
//!
//! `UPDATE_REVIEW=1 cargo test -p tabula-core --test spoken` writes the review lists again.

use std::collections::HashSet;
use std::path::PathBuf;

use tabula_core::Json;
use tabula_core::spoken::{Language, expand};

struct Fixture {
    id: String,
    class: String,
    input: String,
    spoken: String,
    /// The original and what is spoken for it; `None`: as written.
    map: Vec<(String, Option<String>)>,
    sentences: usize,
    review: String,
    /// Marked † in the specification: added after its review.
    dagger: bool,
    /// Another wording that the specification leaves to the native speaker.
    alternative: Option<String>,
}

const LANGUAGES: [(&str, Language); 3] = [
    ("sk", Language::Slovak),
    ("cs", Language::Czech),
    ("en", Language::English),
];

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/spoken")
}

fn text(json: &Json) -> String {
    match json {
        Json::String(text) => text.clone(),
        other => panic!("not a text: {other:?}"),
    }
}

fn list(json: &Json) -> &[Json] {
    match json {
        Json::Array(items) => items,
        other => panic!("not a list: {other:?}"),
    }
}

fn fixtures(language: &str) -> Vec<Fixture> {
    let bytes = std::fs::read(folder().join(format!("{language}.json"))).unwrap();
    let json = Json::parse(&bytes).unwrap();
    let read = |json: &Json| {
        let Json::Object(object) = json else {
            panic!("not an object")
        };
        let field = |key: &str| {
            object
                .get(key)
                .unwrap_or_else(|| panic!("{key} is missing"))
        };
        assert_eq!(text(field("language")), language);
        let piece = |piece: &Json| match list(piece) {
            [original, Json::Null] => (text(original), None),
            [original, spoken] => (text(original), Some(text(spoken))),
            _ => panic!("a piece has two sides"),
        };
        Fixture {
            id: text(field("id")),
            class: text(field("class")),
            input: text(field("input")),
            spoken: text(field("spoken")),
            map: list(field("map")).iter().map(piece).collect(),
            sentences: field("sentences").to_canonical().trim().parse().unwrap(),
            review: text(field("review")),
            dagger: object.get("mark").is_some_and(|mark| text(mark) == "†"),
            alternative: object.get("alternative").map(text),
        }
    };
    list(&json).iter().map(read).collect()
}

#[test]
fn every_fixture_is_sound() {
    for (language, _) in LANGUAGES {
        let mut ids = HashSet::new();
        for fixture in fixtures(language) {
            let id = &fixture.id;
            assert!(ids.insert(id.clone()), "{id} twice");
            assert!(id.starts_with(language), "{id}");
            let input: String = fixture
                .map
                .iter()
                .map(|(original, _)| original.as_str())
                .collect();
            assert_eq!(
                input, fixture.input,
                "{id}: the pieces do not give the input"
            );
            let spoken: String = fixture
                .map
                .iter()
                .map(|(original, spoken)| spoken.as_ref().unwrap_or(original).as_str())
                .collect();
            assert_eq!(
                spoken, fixture.spoken,
                "{id}: the pieces do not give the spoken text"
            );
            let states = ["heard", "unsure", "unchecked", "native"];
            assert!(
                states.contains(&fixture.review.as_str()),
                "{id}: {}",
                fixture.review
            );
        }
    }
}

#[test]
fn every_fixture_is_spoken_as_expected() {
    let mut wrong = Vec::new();
    for (name, language) in LANGUAGES {
        for fixture in fixtures(name) {
            let sentences = expand(&fixture.input, language);
            let map: Vec<_> = sentences
                .iter()
                .flat_map(|sentence| sentence.segments())
                .map(|segment| {
                    let original = &fixture.input[segment.original()];
                    let changed = segment.spoken() != original;
                    (
                        original.to_owned(),
                        changed.then(|| segment.spoken().to_owned()),
                    )
                })
                .collect();
            if map != fixture.map || sentences.len() != fixture.sentences {
                wrong.push(format!(
                    "{} {:?}\n  expected {} {:?}\n  spoken   {} {map:?}",
                    fixture.id,
                    fixture.input,
                    fixture.sentences,
                    fixture.map,
                    sentences.len(),
                ));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// The list for the native speaker: the forms marked † first, then the others, by class.
fn review_list(language: &str) -> String {
    let fixtures = fixtures(language);
    let name = if language == "sk" { "Slovak" } else { "Czech" };
    let mut text = format!(
        "# Read-aloud: {name} forms to check\n\n\
         Made from `{language}.json` by `UPDATE_REVIEW=1 cargo test -p tabula-core --test spoken`. \
         One line per form: what is written → what is spoken. Write the right form behind a wrong \
         line; the correction then goes into `{language}.json`. A form in brackets was heard in the \
         listening test (`heard`), or its author doubted it (`unsure`).\n"
    );
    for dagger in [true, false] {
        text += if dagger {
            "\n## † Not yet seen by a native speaker, please check first\n"
        } else {
            "\n## The other forms\n"
        };
        let part: Vec<_> = fixtures.iter().filter(|f| f.dagger == dagger).collect();
        let mut classes: Vec<&str> = Vec::new();
        for fixture in &part {
            if !classes.contains(&fixture.class.as_str()) {
                classes.push(&fixture.class);
            }
        }
        for class in classes {
            text += &format!("\n### {class}\n\n");
            for fixture in part.iter().filter(|f| f.class == class) {
                let state = match fixture.review.as_str() {
                    "unchecked" => String::new(),
                    state => format!(" ({state})"),
                };
                let or = match &fixture.alternative {
                    Some(alternative) => format!(" — or: {alternative}"),
                    None => String::new(),
                };
                text += &format!("- `{}` → {}{state}{or}\n", fixture.input, fixture.spoken);
            }
        }
    }
    text
}

#[test]
fn the_review_lists_are_current() {
    for language in ["sk", "cs"] {
        let path = folder().join(format!("REVIEW-{language}.md"));
        let expected = review_list(language);
        if std::env::var_os("UPDATE_REVIEW").is_some() {
            std::fs::write(&path, &expected).unwrap();
        }
        let found = std::fs::read_to_string(&path)
            .unwrap_or_default()
            .replace("\r\n", "\n");
        assert!(
            found == expected,
            "write REVIEW-{language}.md again, see the top of this file"
        );
    }
}

/// The places to mark: in bytes here, in UTF-16 units in the editor.
#[test]
fn a_sentence_is_marked_without_the_space_behind_it() {
    let text = "Čaj je za 2 €. 😀 Plocha je 4 m². Koniec";
    let marked: Vec<_> = expand(text, Language::Slovak)
        .iter()
        .map(|sentence| text[sentence.range()].to_owned())
        .collect();
    assert_eq!(marked, ["Čaj je za 2 €.", "😀 Plocha je 4 m².", "Koniec"]);
    assert!(expand("", Language::Slovak).is_empty());
}

/// A piece in which nothing is spoken belongs to the sentence beside it, else to none.
#[test]
fn no_sentence_is_silent() {
    for text in ["😀", " ", "— … !", "😀 😀"] {
        assert!(expand(text, Language::Slovak).is_empty(), "{text:?}");
    }
    let text = "Ahoj. 😀 … Dobre!";
    let sentences = expand(text, Language::Slovak);
    assert_eq!(&text[sentences[0].range()], "Ahoj. 😀 …");
    assert_eq!(&text[sentences[1].range()], "Dobre!");
    assert_eq!(sentences.len(), 2);
}

#[test]
fn a_formula_is_one_word() {
    let spoken = |text, language| expand(text, language)[0].spoken();
    assert_eq!(
        spoken("Platí \u{FFFC}, teda", Language::Slovak),
        "Platí vzorec, teda"
    );
    assert_eq!(
        spoken("Platí\u{FFFC}tedy", Language::Czech),
        "Platí vzorec tedy"
    );
    assert_eq!(
        spoken("\u{FFFC} holds.", Language::English),
        "Formula holds."
    );
}

#[test]
fn an_address_is_not_read_out() {
    let spoken = |text| expand(text, Language::Slovak)[0].spoken();
    assert_eq!(spoken("Pozri https://example.com/a1?b=2."), "Pozri odkaz.");
    assert_eq!(
        spoken("Napíš na a.b1@example.com, prosím."),
        "Napíš na odkaz, prosím."
    );
}
