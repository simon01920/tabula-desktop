// SPDX-License-Identifier: AGPL-3.0-only
//! `cargo run --release -p tabula-store --example search_bench [documents] [words per document]`
//!
//! Default corpus = the search corpus of docs/specs/RELEASE_TEST_MATRIX.md: 10,000 documents, 2 million words.
//! It is synthetic: half the texts Slovak, half English; words drawn with Zipf frequencies from real common words
//! and generated ones, always with the same seed. Times are those of `Store::search` with 50 results, highlights
//! included, on a warm cache.

use std::time::Instant;

use tabula_core::{AppSettings, Database, EntityMeta, Hlc, Record, TaskItem, Uuid};
use tabula_store::{Device, Store};

const SLOVAK: &str = "a je v na sa že to z do o s ako pre by ale po od pri sú bol ktorý aj za podľa rovnica \
    šťastie žltý kôň učiteľ škola úloha skúška dejepis matematika vektor číslo veľký mäkký ľudský vŕba stĺp dážď";
const ENGLISH: &str = "the of and to in a is that it was for on are as with they be at one have this from or had \
    by history equation vector number teacher school homework exam energy water river light force cell";
const SYLLABLES: &[&str] = &[
    "ba", "če", "di", "fo", "hu", "ja", "ká", "le", "mi", "ňo", "pu", "rá", "še", "ti", "vo", "zu",
    "ža", "ľe", "dý", "gô",
];

const DEVICE: Device = Device {
    id: Uuid::from_random([1; 16]),
    hlc_node: 1,
};

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A rank below `count`; rank n comes up about 1/(n+1) as often as rank 0.
    fn zipf(&mut self, count: usize) -> usize {
        let share = (self.next() >> 11) as f64 / (1u64 << 53) as f64;
        ((count as f64 + 1.0).powf(share) - 1.0) as usize
    }
}

fn vocabulary(common: &str, random: &mut Random) -> Vec<String> {
    let mut words: Vec<String> = common.split_whitespace().map(str::to_owned).collect();
    while words.len() < 20_000 {
        let syllables = 2 + random.next() % 3;
        let word = (0..syllables).map(|_| SYLLABLES[random.next() as usize % SYLLABLES.len()]);
        words.push(word.collect());
    }
    words
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(dir) = std::env::var("TABULA_BENCH_CRASH") {
        // Ends like a crash: nothing is closed, and the whole index waits.
        let mut store = Store::open(dir.as_ref(), DEVICE, 0)?;
        store.rebuild_search()?;
        store.catch_up_search()?;
        std::process::exit(0);
    }
    let mut arguments = std::env::args().skip(1).map(|text| text.parse::<usize>());
    let documents = arguments.next().unwrap_or(Ok(10_000))?;
    let words = arguments.next().unwrap_or(Ok(200))?;

    let mut random = Random(0x7AB0_1A00);
    let vocabularies = [
        vocabulary(SLOVAK, &mut random),
        vocabulary(ENGLISH, &mut random),
    ];
    let mut text = |vocabulary: &[String], words: usize| {
        let words = (0..words).map(|_| vocabulary[random.zipf(vocabulary.len())].as_str());
        words.collect::<Vec<_>>().join(" ")
    };
    let meta = EntityMeta::created(Hlc::new(1, 0, 1).ok_or("clock")?);
    let empty = r#"{"id":"00000000-0000-4000-8000-000000000000","meta":{"createdAt":"000000000000000-0000000000-0000000000000000","fieldClocks":{},"isDeleted":false,"updatedAt":"000000000000000-0000000000-0000000000000000"},"title":"","kind":"homework","priority":"normal","subtasks":[],"attachments":[]}"#;
    let empty = TaskItem::decode(empty.as_bytes())?;
    let mut database = Database::new(AppSettings::untouched());
    let mut bytes = 0;
    for number in 0..documents {
        let vocabulary = &vocabularies[number % 2];
        let notes = text(vocabulary, words);
        bytes += notes.len();
        let mut task = empty.clone();
        task.id = Uuid::from_random((number as u128).to_be_bytes())
            .to_string()
            .parse()?;
        task.meta = meta.clone();
        task.title = text(vocabulary, 4);
        task.notes = Some(notes);
        database.tasks.push(task);
    }

    let dir = std::env::temp_dir().join(format!("tabula-search-bench-{}", std::process::id()));
    println!(
        "{documents} documents, {words} words each, {:.1} MB text, {} build",
        bytes as f64 / 1e6,
        if cfg!(debug_assertions) {
            "DEBUG"
        } else {
            "release"
        }
    );
    let mut store = Store::open(&dir, DEVICE, 0)?;
    let timed = |name: &str, start: Instant| println!("{name:<34}{:>9.1} ms", ms(start));
    let start = Instant::now();
    store.import(&database, 0)?;
    timed("import and index", start);
    let start = Instant::now();
    store.rebuild_search()?;
    timed("empty the index", start);
    let mut longest: f64 = 0.0;
    while !{
        let start = Instant::now();
        let complete = store.catch_up_search()?;
        longest = longest.max(ms(start));
        complete
    } {}
    println!("longest portion{longest:>28.1} ms");
    timed("rebuild the index", start);
    drop(store);
    std::process::Command::new(std::env::current_exe()?)
        .env("TABULA_BENCH_CRASH", &dir)
        .status()?;
    let start = Instant::now();
    let mut store = Store::open(&dir, DEVICE, 0)?;
    timed("open after a crash, index behind", start);
    assert!(store.check_is_due() && !store.search_is_complete()?);
    let start = Instant::now();
    while !store.catch_up_search()? {}
    timed("catch up", start);
    let start = Instant::now();
    store.reader()?.check()?;
    timed("check of the whole file", start);
    drop(store);
    let start = Instant::now();
    let store = Store::open(&dir, DEVICE, 0)?;
    timed("open", start);
    let start = Instant::now();
    store.backup(tabula_store::Reason::Manual, 0)?;
    timed("backup with full check", start);
    let start = Instant::now();
    store.load()?;
    timed("load all records", start);
    let start = Instant::now();
    store.search("rovnica", 50)?;
    timed("first query after opening", start);

    // Rarer words come from fixed ranks of the generated part.
    let word = |rank: usize| vocabularies[0][rank].clone();
    let beginning = |rank: usize, letters: usize| word(rank).chars().take(letters).collect();
    let classes: [(&str, Vec<String>); 8] = [
        (
            "single word, accented",
            vec!["šťastie".into(), "žltý".into(), word(500), word(3_000)],
        ),
        (
            "single word, no accents",
            vec![
                "stastie".into(),
                "zlty".into(),
                "equation".into(),
                "history".into(),
            ],
        ),
        (
            "beginning, 3 letters",
            vec![
                "rov".into(),
                "equ".into(),
                beginning(300, 3),
                beginning(900, 3),
            ],
        ),
        (
            "beginning, 2 letters",
            vec!["ro".into(), "th".into(), beginning(300, 2), "st".into()],
        ),
        (
            "very common word",
            vec!["a".into(), "je".into(), "the".into(), "of".into()],
        ),
        (
            "two very common words",
            vec![
                "a je".into(),
                "the of".into(),
                "na sa".into(),
                "to in".into(),
            ],
        ),
        (
            "no result",
            vec!["xylofon".into(), "qq".into(), "stastie equation".into()],
        ),
        (
            "hostile",
            vec![
                "a ".repeat(128),
                "a-".repeat(128),
                "a je na sa of to in is that it".into(),
                "ba če di fo hu ja ká le mi ňo".into(),
            ],
        ),
    ];
    println!(
        "\n{:<28}{:>8}{:>10}{:>10}{:>10}",
        "50 best, ms", "matches", "median", "p95", "worst"
    );
    for (name, queries) in classes {
        let mut most = 0;
        for query in &queries {
            most = most.max(store.search(query, usize::MAX)?.hits.len());
        }
        let mut times = Vec::new();
        for query in queries.iter().cycle().take(200) {
            let start = Instant::now();
            store.search(query, 50)?;
            times.push(ms(start));
        }
        times.sort_by(f64::total_cmp);
        println!(
            "{name:<28}{most:>8}{:>10.2}{:>10.2}{:>10.2}",
            times[100], times[190], times[199]
        );
    }
    drop(store);
    std::fs::remove_dir_all(&dir)?;
    Ok(())
}

fn ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1e3
}
