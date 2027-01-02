// SPDX-License-Identifier: MIT OR Apache-2.0
//! Words for lesson types and exams in the languages of the apps. The lists of the mobile apps, folded when compared.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use crate::model::{ExamKind, LessonType};
use crate::text_fold::{fold, parts};

const TYPE_WORDS: [(LessonType, &[&str]); 4] = [
    (
        LessonType::Lecture,
        &[
            "lecture",
            "lect",
            "lec",
            "prednaska",
            "pred",
            "prednasky",
            "vorlesung",
            "vl",
            "wyklad",
            "eloadas",
            "ea",
            "curs",
            "cours",
            "cm",
            "лекція",
            "лекция",
            "лек",
            "предавање",
            "predavanje",
            "講義",
            "讲座",
            "讲课",
            "講課",
        ],
    ),
    (
        LessonType::Seminar,
        &[
            "seminar",
            "sem",
            "seminare",
            "seminarium",
            "seminaire",
            "семінар",
            "семинар",
            "ゼミ",
            "研讨课",
            "討論課",
        ],
    ),
    (
        LessonType::Lab,
        &[
            "lab",
            "laboratory",
            "labs",
            "laboratorium",
            "laboratorne",
            "labor",
            "laborator",
            "tp",
            "лаб",
            "лабораторна",
            "лабораторија",
            "実験",
            "实验",
            "實驗",
        ],
    ),
    (
        LessonType::Tutorial,
        &[
            "tutorial",
            "tut",
            "cvicenie",
            "cviceni",
            "cv",
            "cvic",
            "cwiczenia",
            "cw",
            "ubung",
            "ub",
            "ue",
            "gyakorlat",
            "gyak",
            "gy",
            "td",
            "practica",
            "practical",
            "практичне",
            "практ",
            "вежбе",
            "vezbe",
            "演習",
            "习题课",
            "習題課",
        ],
    ),
];

static TYPES: LazyLock<BTreeMap<String, LessonType>> = LazyLock::new(|| {
    let words = TYPE_WORDS.iter();
    let words = words.flat_map(|(kind, words)| words.iter().map(move |word| (word, kind)));
    words
        .map(|(word, kind)| (fold(word), kind.clone()))
        .collect()
});

/// What one letter in brackets means in a timetable of this language.
fn letter_type(language: &str, letter: &str) -> Option<LessonType> {
    use LessonType::*;
    Some(match (language, letter) {
        ("sk" | "cs", "p")
        | ("pl", "w")
        | ("ro", "c")
        | ("hu", "e")
        | ("de", "v")
        | ("en", "l") => Lecture,
        ("sk" | "cs" | "pl", "c") | ("hu", "g") | ("de", "u") | ("en", "t") => Tutorial,
        ("sk" | "cs" | "pl" | "ro" | "de" | "en", "s") => Seminar,
        ("sk" | "cs" | "pl" | "ro" | "hu", "l") | ("de", "p") => Lab,
        _ => return None,
    })
}

pub(super) fn lesson_type(
    text: &str,
    is_bracketed: bool,
    languages: &[&str],
) -> Option<LessonType> {
    let word = fold(text);
    let word = word.trim_matches(|character| "()[]（）.,:;".contains(character));
    if let Some(found) = TYPES.get(word) {
        return Some(found.clone());
    }
    if !is_bracketed || word.chars().count() != 1 {
        return None;
    }
    let language = |tag: &&str| tag.chars().take(2).collect::<String>().to_lowercase();
    languages
        .iter()
        .find_map(|tag| letter_type(&language(tag), word))
}

/// Whole words, and words of languages without spaces that are found anywhere. The first kind that is named counts.
type ExamWords = &'static [(ExamKind, &'static [&'static str], &'static [&'static str])];

/// Names of exams that are clear.
const EXAMS: ExamWords = &[
    (ExamKind::Quiz, &["kviz", "quiz"], &[]),
    (ExamKind::Midterm, &["midterm"], &[]),
    (ExamKind::Test, &["test", "pisomka", "previerka"], &[]),
    (ExamKind::Oral, &["kolokvium", "colloquium"], &[]),
    (
        ExamKind::Final,
        &[
            "skuska", "zkouska", "exam", "examen", "prufung", "egzamin", "vizsga",
        ],
        &[],
    ),
];

/// More words, which only suggest one: the student confirms each.
const SUGGESTIONS: ExamWords = &[
    (
        ExamKind::Quiz,
        &["kartkówka", "interro"],
        &["小テスト", "测验", "小测"],
    ),
    (
        ExamKind::Midterm,
        &["partiel"],
        &["中間試験", "期中考试", "期中考試"],
    ),
    (
        ExamKind::Test,
        &[
            "zápočet",
            "písemka",
            "sprawdzian",
            "zaliczenie",
            "kolokwium",
            "zárthelyi",
            "dolgozat",
            "klassenarbeit",
            "залік",
            "контрольна",
            "тест",
            "контролни",
            "kontrolni",
        ],
        &["テスト"],
    ),
    (
        ExamKind::Oral,
        &["colocviu", "колоквијум", "kolokvijum"],
        &[],
    ),
    (ExamKind::Written, &["klausur"], &[]),
    (
        ExamKind::Final,
        &["examination", "іспит", "екзамен", "испит", "ispit"],
        &["試験", "考试", "考試", "期末"],
    ),
];

type FoldedWords = Vec<(ExamKind, Vec<String>, Vec<String>)>;
static FOLDED: LazyLock<[FoldedWords; 2]> = LazyLock::new(|| {
    let folded = |words: &[&str]| words.iter().map(|word| fold(word)).collect();
    [EXAMS, SUGGESTIONS].map(|list| {
        let list = list.iter();
        list.map(|(kind, words, unspaced)| (kind.clone(), folded(words), folded(unspaced)))
            .collect()
    })
});

/// The kind of exam that a title or a category names.
pub(super) fn exam_kind(text: &str) -> Option<ExamKind> {
    let text = fold(text);
    let words: BTreeSet<_> = parts(&text, |character| !character.is_alphabetic())
        .into_iter()
        .collect();
    let names = |(_, whole, unspaced): &&(_, Vec<String>, Vec<String>)| {
        whole.iter().any(|word| words.contains(&**word))
            || unspaced.iter().any(|word| text.contains(&**word))
    };
    let mut lists = FOLDED.iter();
    lists.find_map(|list| Some(list.iter().find(names)?.0.clone()))
}
