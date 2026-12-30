// SPDX-License-Identifier: MIT OR Apache-2.0
//! What must hold for any text at all (READ_ALOUD §10.3), and the speed.

use std::time::{Duration, Instant};

use proptest::prelude::*;
use tabula_core::spoken::{Language, Sentence, expand};

const LANGUAGES: [Language; 3] = [Language::Slovak, Language::Czech, Language::English];

fn spoken(sentences: &[Sentence]) -> String {
    sentences.iter().map(Sentence::spoken).collect()
}

/// Full cover, no lost word, no number left.
fn check(text: &str, language: Language) {
    let sentences = expand(text, language);
    if sentences.is_empty() {
        assert!(!text.contains(char::is_alphanumeric), "{text:?} is silent");
        return;
    }
    let mut position = 0;
    for sentence in &sentences {
        assert!(
            sentence.spoken().contains(char::is_alphanumeric),
            "a silent sentence in {text:?}"
        );
        let range = sentence.range();
        assert!(position <= range.start && text.get(range).is_some());
        for segment in sentence.segments() {
            let original = segment.original();
            assert_eq!(original.start, position, "a gap or overlap in {text:?}");
            assert!(original.start < original.end);
            position = original.end;
            let original = &text[original];
            if original.chars().any(char::is_alphanumeric) {
                let says = segment.spoken().chars().any(char::is_alphanumeric);
                assert!(says, "{original:?} is lost in {text:?}");
            }
        }
    }
    assert_eq!(position, text.len(), "{text:?} is not covered");
    let spoken = spoken(&sentences);
    assert!(
        !spoken.contains(char::is_numeric),
        "{text:?} gives {spoken:?}"
    );
}

/// Pieces that the rules look for, so that they meet in every order.
fn pieces() -> impl Strategy<Value = String> {
    let piece = prop::sample::select(vec![
        "1",
        "2",
        "3",
        "5",
        "12",
        "15",
        "007",
        "45",
        "123",
        "000",
        "1989",
        "2025",
        "1234567",
        "99999999999999999999",
        ".",
        ",",
        ":",
        "-",
        "–",
        "−",
        "/",
        " ",
        " ",
        " ",
        "\u{A0}",
        "\n",
        "+",
        "=",
        "%",
        "€",
        "£",
        "°C",
        "²",
        "₂",
        "½",
        "Ⅳ",
        "①",
        "٣",
        "§",
        "(",
        ")",
        "!",
        "?",
        "„",
        "“",
        "A",
        "a",
        "v",
        "s",
        "o",
        "od",
        "do",
        "na",
        "se",
        "the",
        "kg",
        "m",
        "km/h",
        "hod.",
        "mil.",
        "kapitola",
        "kapitole",
        "strana",
        "strany",
        "knihy",
        "kníh",
        "žiaci",
        "žáky",
        "marca",
        "května",
        "března",
        "March",
        "storočie",
        "století",
        "Karol",
        "Karla",
        "Henry",
        "IV",
        "II.B",
        "XIX",
        "napr.",
        "atď.",
        "t. j.",
        "tzv.",
        "č.",
        "s.",
        "st.",
        "tel.",
        "PSČ",
        "mierka",
        "poměr",
        "ratio",
        "pages",
        "st",
        "th",
        "am",
        "krát",
        "H",
        "O",
        "Potom",
        "slovo",
        "😀",
        "\u{FFFC}",
        "www.a.sk",
        "e\u{301}",
        "x",
        "√",
        "≤",
        "mld.",
        "h",
        "3x",
        "-",
        "=",
    ]);
    prop::collection::vec(piece, 0..24).prop_map(|pieces| pieces.concat())
}

/// Words as in a note, without anything that a rule changes.
fn plain_text() -> impl Strategy<Value = String> {
    let word = prop::sample::select(vec![
        "Učiteľka",
        "nám",
        "vysvetlila,",
        "ako",
        "funguje",
        "ľudské",
        "srdce.",
        "Potom",
        "a",
        "v",
        "slovensko-český",
        "– áno –",
        "„Prečo?“",
        "(nie)",
        "DNA",
        "EÚ",
        "CD",
        "MIX",
        "J. Novák",
        "R.U.R.",
        "Jana D.",
        "It's",
        "think…",
        "well!",
        "Kapitola",
        "strana",
        "\n",
        "e\u{301}",
        "日本",
        "Привет",
    ]);
    prop::collection::vec(word, 0..30).prop_map(|words| format!("Slovo {}", words.join(" ")))
}

/// Phrases as they stand in notes.
fn phrases() -> impl Strategy<Value = String> {
    let phrase = prop::sample::select(vec![
        "do 15. 3. 2025",
        "o 8:45",
        "3. kapitola",
        "2 knihy",
        "s 3 kamarátmi",
        "25 %",
        "−5 °C",
        "60 km/h",
        "4 m²",
        "4,50 €",
        "£4.50",
        "1/2 kg",
        "3:2",
        "v pomere 3:2",
        "12–18",
        "II.B",
        "Ferdinand IV.",
        "XIX. storočie",
        "napr. v škole",
        "atď.",
        "tzv. nová",
        "a² + b² = c²",
        "H₂O",
        "A-12",
        "5-krát",
        "1 250 000",
        "+421 900 000 000",
        "v roku 1989",
        "slovo",
        "Potom",
        "Jana D.",
        "x = -3",
        "the 1990s",
        "March 15",
        "3rd",
        "World War II",
        "č. 5",
        "1., 2. a 3. ročník",
    ]);
    prop::collection::vec(phrase, 1..12).prop_map(|phrases| phrases.join(" "))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    #[test]
    fn any_text_is_covered_and_has_no_digit(text in any::<String>()) {
        LANGUAGES.iter().for_each(|language| check(&text, *language));
    }

    #[test]
    fn any_mixture_is_covered_and_has_no_digit(text in pieces()) {
        LANGUAGES.iter().for_each(|language| check(&text, *language));
    }

    #[test]
    fn plain_text_comes_back_unchanged(text in plain_text()) {
        for language in LANGUAGES {
            prop_assert_eq!(&spoken(&expand(&text, language)), &text);
        }
    }

    #[test]
    fn spoken_text_is_stable(text in phrases()) {
        for language in LANGUAGES {
            let once = spoken(&expand(&text, language));
            prop_assert_eq!(&spoken(&expand(&once, language)), &once, "from {:?}", text);
        }
    }
}

#[test]
fn every_character_that_is_a_number_is_read() {
    for sign in (0..=0x10FFFF)
        .filter_map(char::from_u32)
        .filter(|c| c.is_numeric())
    {
        for text in [sign.to_string(), format!("a{sign}b"), format!("3{sign}")] {
            LANGUAGES
                .iter()
                .for_each(|language| check(&text, *language));
        }
    }
}

/// The least time of two runs.
fn time(text: &str, language: Language) -> Duration {
    let run = || {
        let start = Instant::now();
        std::hint::black_box(expand(text, language));
        start.elapsed()
    };
    (0..2).map(|_| run()).min().unwrap()
}

/// Ten times the text may take little more than ten times as long. Quadratic work would take
/// a hundred times as long.
#[test]
fn long_text_takes_linear_time() {
    let note = "V 3. kapitole je 25 žiakov, t. j. asi 12,5 % z 1 250 000 ľudí. Skúška je 15. 3. 2025 \
                o 8:45 na s. 12–18 a v = s / t. Učiteľka nám vysvetlila, ako funguje ľudské srdce. ";
    let hostile = [
        note,
        "1",
        "1 ",
        "12 ",
        "123 ",
        "0 ",
        "00",
        "1.",
        "1. ",
        "1., ",
        "1. a ",
        "1:",
        "1/",
        "1-",
        "1–2 ",
        "-",
        "- ",
        "+",
        "a",
        "a.",
        "a-",
        "A1",
        "₂",
        "²",
        "(",
        "(a",
        "((a@",
        "@",
        ".",
        ". ",
        ") ",
        "“",
        " ",
        "\n",
        "=",
        "x=",
        "a²",
        "I. ",
        "I.",
        "Karol ",
        "www.",
        "a_",
        "https://a ",
        "1,",
        "1,234,",
        "x-",
        "2x-3 = ",
        "1 : ",
        "(1",
        "s. 1, ",
        "1x a ",
        "1 234 ",
        "+1 ",
        "2025-",
        "č.",
        "15. marca ",
        "krásne ",
        "1 krásne ",
    ];
    for piece in hostile {
        for language in LANGUAGES {
            let of = |characters: usize| piece.repeat(characters / piece.chars().count());
            let short = time(&of(2_000), language).max(Duration::from_micros(200));
            let long = time(&of(20_000), language);
            assert!(
                long < short * 40,
                "{piece:?} {language:?}: {short:?}, then {long:?}"
            );
        }
    }
    for language in LANGUAGES {
        let text = note.repeat(100_000 / note.chars().count());
        let took = time(&text, language);
        let speed = text.chars().count() as f64 / took.as_secs_f64() / 1000.0;
        println!("{language:?}: {speed:.0} characters per millisecond");
    }
}
