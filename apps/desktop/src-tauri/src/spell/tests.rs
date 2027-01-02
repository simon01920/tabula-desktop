// SPDX-License-Identifier: AGPL-3.0-only
//! Spell-check and packs together, with real worker processes: the worker is this test program, started again for
//! [`the_worker_itself`]. The dictionaries are made here; the real ones are only in the ignored test at the end.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

use tabula_dictionaries::{MANIFEST, Pack, catalogue, pack, recipes::RECIPES, sha256};
use tabula_update_server::{Answer, Server};
use tempfile::TempDir;

use super::*;
use crate::packs::PackState;
use crate::state::{AppState, Dev};

const RULES: &str = "SET UTF-8\nTRY aábcčdeéhiíjklľmnňoóprsštťuúvyýzž\nMAP 2\nMAP aá\nMAP sš\n";
const WORDS: &str = "8\nškola\nžiak\nkniha\npero\natď.\nBratislava\nučiteľka\nmatematika\n";
/// Two faults of `spellbook` (issue 22) in a few letters: one overflows the stack, the other takes for ever.
const OVERFLOWS: (&str, &str) = (
    "COMPOUNDFLAG A\nSIMPLIFIEDTRIPLE\nCOMPOUNDMIN 1\n",
    "2\na/A\nškola\n",
);
const EXPLODES: (&str, &str) = (
    "COMPOUNDFLAG A\nCOMPOUNDMIN 1\n",
    "4\na/A\naa/A\naaa/A\nškola\n",
);

#[test]
fn the_worker_itself() {
    if std::env::args().any(|word| word == "--exact") {
        worker::run();
    }
}

/// These tests start processes that work as hard as they can. Side by side they would starve the tests of the updater,
/// which have short limits by the clock.
fn alone() -> MutexGuard<'static, ()> {
    static TESTS: Mutex<()> = Mutex::new(());
    lock(&TESTS)
}

fn program() -> Program {
    Program {
        path: std::env::current_exe().expect("own path"),
        arguments: ["spell::tests::the_worker_itself", "--exact", "--nocapture"]
            .map(Into::into)
            .to_vec(),
    }
}

fn made(language: &str, version: &str, (rules, words): (&str, &str)) -> Pack {
    let files = BTreeMap::from([
        (format!("{language}.aff"), rules.into()),
        (format!("{language}.dic"), words.into()),
        ("LICENSE.txt".to_owned(), b"free".to_vec()),
    ]);
    let source = "https://example.org/dictionary";
    pack(language, version, "MPL-2.0", source, files)
}

fn put(folder: &Path, pack: &Pack) {
    let folder = folder.join(&pack.language).join(&pack.version);
    std::fs::create_dir_all(&folder).expect("folder");
    for (name, bytes) in &pack.files {
        std::fs::write(folder.join(name), bytes).expect("file");
    }
}

fn open(folder: &Path, site: Site, limits: Limits) -> Spelling {
    Spelling::with(folder.to_path_buf(), true, site, program(), limits)
}

fn none() -> Site {
    Site::of_test(String::new(), r#"{"format":1,"packs":[]}"#)
}

/// With these packs already there.
fn with(packs: &[Pack]) -> (Spelling, TempDir) {
    with_limits(packs, LIMITS)
}

fn with_limits(packs: &[Pack], limits: Limits) -> (Spelling, TempDir) {
    let folder = tempfile::tempdir().expect("folder");
    packs.iter().for_each(|pack| put(folder.path(), pack));
    (open(folder.path(), none(), limits), folder)
}

fn slovak() -> Pack {
    made("sk", "1", (RULES, WORDS))
}

fn list(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

/// The wrong words themselves, and the states.
fn check(
    spelling: &Spelling,
    languages: &[&str],
    words: &[&str],
) -> (Vec<String>, Vec<SpellState>) {
    let found = spelling.check(&list(languages), &list(words), &Accepted::default());
    let wrong = found.wrong.iter().map(|&at| words[at as usize].to_owned());
    (wrong.collect(), found.states)
}

fn wrong(spelling: &Spelling, languages: &[&str], words: &[&str]) -> Vec<String> {
    check(spelling, languages, words).0
}

fn wait(what: &str, mut is_done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !is_done() {
        assert!(start.elapsed() < Duration::from_secs(60), "{what}");
        thread::sleep(Duration::from_millis(10));
    }
}

fn view(spelling: &Spelling, language: &str) -> PackView {
    let mut packs = spelling.status().packs.into_iter();
    packs.find(|pack| pack.language == language).expect("there")
}

// ---- checking ----

#[test]
fn wrong_words_are_found_and_everything_that_is_no_word_is_left_alone() {
    let _alone = alone();
    let (spelling, _folder) = with(&[slovak()]);
    let words = [
        "škola",
        "skola",
        "Škola",
        "ŠKOLA",
        "s\u{30c}kola", // typed with a separate accent
        "ško\u{ad}la",  // a soft hyphen came along
        "atď",          // the editor has cut off the full stop
        "knyha",
        "H2O",
        "3",
        "",
        " ",
        "dve slová",
        "школа",
        "がっこう",
        "\u{1f52d}",
        "a\0b",
        &"š".repeat(41),
        &"a".repeat(100_000),
    ];
    let (found, states) = check(&spelling, &["sk"], &words);
    assert_eq!(found, ["skola", "knyha"]);
    assert_eq!(states, [SpellState::Checked]);
}

#[test]
fn a_word_is_wrong_only_when_every_language_of_its_script_has_refused_it() {
    let _alone = alone();
    let german = made("de", "1", ("SET UTF-8\n", "2\nSchule\nBuch\n"));
    let serbian = made("sr", "1", ("SET UTF-8\n", "1\nшкола\n"));
    let (spelling, _folder) = with(&[slovak(), german, serbian]);
    let words = ["škola", "Schule", "Blorf", "школа", "књига"];
    use SpellState::*;
    for (languages, expected, states) in [
        (&["sk"][..], &["Schule", "Blorf"][..], &[Checked][..]),
        (&["sk", "de"], &["Blorf"], &[Checked, Checked]),
        (
            &["sk", "sr"],
            &["Schule", "Blorf", "књига"],
            &[Checked, Checked],
        ),
        // Czech could know the word, and nobody can ask it: nothing is marked that could be right.
        (&["sk", "cs"], &[], &[Checked, NotAvailable]),
        // Ukrainian is no excuse for Latin words.
        (
            &["sk", "uk"],
            &["Schule", "Blorf"],
            &[Checked, NotAvailable],
        ),
        (
            &["ja", "sk"],
            &["Schule", "Blorf"],
            &[NotAvailable, Checked],
        ),
        (&["none"], &[], &[NotAvailable]),
        (&["xx"], &[], &[NotAvailable]),
        (&["../sk"], &[], &[NotAvailable]),
    ] {
        let found = check(&spelling, languages, &words);
        assert_eq!(found, (list(expected), states.to_vec()), "{languages:?}");
    }
}

#[test]
fn own_words_count_at_once_in_their_language_and_ignored_ones_in_every() {
    let _alone = alone();
    let folder = tempfile::tempdir().expect("folder");
    put(folder.path(), &slovak());
    let _run = crate::commands::one_at_a_time();
    let dev = Dev {
        fixture: Some("secondary".to_owned()),
        ..Dev::default()
    };
    let state = AppState::open(Path::new("unused"), dev);
    let state = state.with_spelling(open(folder.path(), none(), LIMITS));
    let words = list(&["fyzikárka", "Fyzikárka", "blorf", "knyha"]);
    let check_in = |languages: &[&str]| {
        let languages = list(languages);
        let own = state.own_words(&languages);
        state.spelling().check(&languages, &words, &own).wrong
    };
    let check = || check_in(&["sk"]);
    assert_eq!(check(), [0, 1, 2, 3]);
    let add = |language: &str| {
        let added = state.change(crate::state::Step::Notebook(Some("word.add"), &|edit| {
            edit.add_word("fyzikárka", language).map(|_| ())
        }));
        added.expect("added");
    };
    // For German, which is no language of this note, and then a language of it (DATA_MODEL §3.5a).
    add("de");
    assert_eq!(check(), [0, 1, 2, 3]);
    assert_eq!(check_in(&["sk", "en"]), [0u32; 0], "English has no pack");
    add("sk");
    assert_eq!(check(), [2, 3]);
    assert!(state.spelling().ignore("blorf"));
    assert!(!state.spelling().ignore("two words"));
    assert_eq!(check(), [3]);
    let status = state.turn_spelling(false).expect("saved");
    assert!(!status.is_on);
    assert!(check().is_empty());
    assert!(state.turn_spelling(true).expect("saved").is_on);
    assert_eq!(check(), [3]);
    state.close();
}

#[test]
fn suggestions_are_few_and_never_change_a_mark() {
    let _alone = alone();
    let (spelling, _folder) = with(&[slovak()]);
    let suggest = |word: &str| spelling.suggest(&list(&["sk"]), word).words;
    assert_eq!(suggest("skola")[0], "škola");
    assert_eq!(suggest("ucitelka"), ["učiteľka"]); // only the slow search finds it
    for word in ["X", "", "two words", "школа", "3"] {
        assert!(suggest(word).is_empty(), "{word}");
    }
    assert_eq!(wrong(&spelling, &["sk"], &["skola"]), ["skola"]);

    // Late or broken, however often: the word stays marked, and the language does not rest.
    let limits = Limits {
        suggestions: limit(0, 0),
        ..LIMITS
    };
    let (spelling, _folder) = with_limits(&[slovak()], limits);
    let words = ["skola", "ziak", "knyha", "perro", "blorf", "škola"];
    for word in &words[..5] {
        assert!(spelling.suggest(&list(&["sk"]), word).words.is_empty());
        let (found, states) = check(&spelling, &["sk"], &words);
        assert_eq!(
            (found.as_slice(), &states[..]),
            (&list(&words[..5])[..], &[SpellState::Checked][..])
        );
    }
}

fn limit(work: u64, clock: u64) -> Limit {
    Limit {
        work: Duration::from_millis(work),
        clock: Duration::from_millis(clock),
    }
}
use tabula_helper::Limit;

// ---- the worker ----

#[test]
fn a_word_that_breaks_the_worker_costs_only_itself() {
    let _alone = alone();
    let (spelling, _folder) = with(&[made("sk", "1", OVERFLOWS)]);
    let words = ["skola", "aab", "škola", "knyha"];
    let expected = (list(&["skola", "knyha"]), vec![SpellState::Checked]);
    assert_eq!(check(&spelling, &["sk"], &words), expected);
    let restarts = |spelling: &Spelling| lock(&spelling.0.engine).restarts("sk");
    assert_eq!(restarts(&spelling), 1);
    assert_eq!(check(&spelling, &["sk"], &words), expected);
    assert_eq!(restarts(&spelling), 1, "it is not asked again");
    // The fourth in a minute is one too many. Nothing is marked any more, and every question is still answered.
    let (found, states) = check(&spelling, &["sk"], &["aabb", "aaab", "aabbb", "skola"]);
    assert_eq!((found.len(), states), (0, vec![SpellState::Paused]));
    assert!(wrong(&spelling, &["sk"], &["skola"]).is_empty());
}

#[test]
fn a_word_that_takes_for_ever_is_given_up() {
    let _alone = alone();
    let (spelling, _folder) = with(&[made("sk", "1", EXPLODES)]);
    let endless = "a".repeat(39) + "q";
    let start = Instant::now();
    let found = check(&spelling, &["sk"], &["skola", &endless]);
    assert_eq!(found, (list(&["skola"]), vec![SpellState::Checked]));
    // A request of its own: without processor time (macOS) the word has used up the first one.
    assert_eq!(wrong(&spelling, &["sk"], &["knyha"]), ["knyha"]);
    assert!(start.elapsed() < Duration::from_secs(30));
}

#[test]
fn there_are_at_most_two_workers_and_idle_ones_end() {
    let _alone = alone();
    let other = |language| made(language, "1", ("SET UTF-8\n", "1\nx\n"));
    let limits = Limits {
        idle: Duration::from_secs(5),
        ..LIMITS
    };
    let (spelling, _folder) = with_limits(&[slovak(), other("de"), other("cs")], limits);
    let running = || {
        let engine = lock(&spelling.0.engine);
        list(&engine.languages())
    };
    wrong(&spelling, &["sk"], &["a"]);
    wrong(&spelling, &["de"], &["a"]);
    wrong(&spelling, &["sk"], &["a"]);
    assert_eq!(running(), ["sk", "de"]);
    wrong(&spelling, &["cs"], &["a"]);
    assert_eq!(running(), ["sk", "cs"], "German was used longest ago");
    wait("idle workers end", || running().is_empty());
    assert_eq!(
        wrong(&spelling, &["sk"], &["skola"]),
        ["skola"],
        "and come back"
    );
    spelling.turn(false);
    assert!(running().is_empty());
}

#[test]
fn the_end_of_the_app_waits_for_no_worker() {
    let _alone = alone();
    let (spelling, _folder) = with(&[slovak()]);
    wrong(&spelling, &["sk"], &["skola"]);
    let asked = spelling.clone();
    // As if a word took for ever.
    let hung = thread::spawn(move || {
        let mut engine = lock(&asked.0.engine);
        let helper = engine.worker("sk").expect("running");
        helper.send(tabula_helper::frame(worker::HANG, &[]));
        helper.reply(10, limit(60_000, 60_000))
    });
    thread::sleep(Duration::from_millis(200));
    let start = Instant::now();
    spelling.stop();
    assert!(start.elapsed() < Duration::from_secs(5));
    assert!(hung.join().expect("ended").is_err());
    let (found, states) = check(&spelling, &["sk"], &["skola"]);
    assert_eq!((found.len(), states), (0, vec![SpellState::NoWorker]));
    assert_eq!(
        view(&spelling, "sk").state,
        PackState::Ready,
        "the pack is not to blame"
    );
    spelling.resume();
    assert_eq!(wrong(&spelling, &["sk"], &["skola"]), ["skola"]);

    // Ended and allowed again before anybody asked, as after an update that did not start; or by the system.
    spelling.stop();
    spelling.resume();
    assert_eq!(
        wrong(&spelling, &["sk"], &["skola"]),
        ["skola"],
        "not blamed"
    );
    assert_eq!(lock(&spelling.0.engine).restarts("sk"), 0);
}

/// A file that another program holds is not a damaged one.
#[test]
#[cfg(windows)]
fn a_pack_that_cannot_be_read_now_is_kept() {
    use std::os::windows::fs::OpenOptionsExt;
    let _alone = alone();
    let (spelling, folder) = with(&[slovak()]);
    let file = folder.path().join("sk/1/sk.dic");
    let held = std::fs::File::options()
        .read(true)
        .share_mode(0)
        .open(&file);
    let (_, states) = check(&spelling, &["sk"], &["skola"]);
    assert_eq!(states, [SpellState::NoWorker]);
    drop(held.expect("held"));
    assert!(file.exists());
    assert_eq!(view(&spelling, "sk").state, PackState::Ready);
}

#[test]
fn without_a_worker_nothing_is_marked() {
    let _alone = alone();
    let folder = tempfile::tempdir().expect("folder");
    put(folder.path(), &slovak());
    let program = Program {
        path: folder.path().join("not there"),
        arguments: vec![],
    };
    let spelling = Spelling::with(folder.path().into(), true, none(), program, LIMITS);
    for _ in 0..2 {
        let (found, states) = check(&spelling, &["sk"], &["skola"]);
        assert_eq!((found.len(), states), (0, vec![SpellState::NoWorker]));
    }
    assert_eq!(view(&spelling, "sk").state, PackState::Ready);
}

/// The reviewer's finding R2: each word below its own limit, and all together for minutes.
#[test]
fn a_request_has_an_end_and_says_what_it_did_not_reach() {
    let _alone = alone();
    let limits = Limits {
        words: limit(300, 10_000),
        ..LIMITS
    };
    let (spelling, _folder) = with_limits(&[made("sk", "1", EXPLODES)], limits);
    wrong(&spelling, &["sk"], &["skola"]); // loaded
    // Some milliseconds each, for as many as are allowed.
    let mut words = vec!["skola".to_owned()];
    words.resize(MAX_WORDS, "a".repeat(14) + "q");
    let start = Instant::now();
    let found = spelling.check(&list(&["sk"]), &words, &Accepted::default());
    println!(
        "{:?} for {} words, {} not reached",
        start.elapsed(),
        words.len(),
        found.unchecked.len()
    );
    assert!(start.elapsed() < Duration::from_secs(10));
    assert_eq!(found.states, [SpellState::Checked]);
    assert_eq!(found.wrong[0], 0);
    assert!(found.wrong.len() > 1 && !found.unchecked.is_empty());
    // Each word is in exactly one list here, for none of them is right.
    let mut all = [found.wrong, found.unchecked].concat();
    all.sort_unstable();
    assert!(all.into_iter().eq(0..MAX_WORDS as u32));
    // No word is to blame, and the next request is served at once.
    assert_eq!(lock(&spelling.0.engine).restarts("sk"), 0);
    let next = Instant::now();
    assert_eq!(wrong(&spelling, &["sk"], &["škola", "knyha"]), ["knyha"]);
    assert!(next.elapsed() < Duration::from_secs(10));
}

/// "Off" and "Remove" do not wait for a request that takes long, and no word is blamed for it.
#[test]
fn switching_off_ends_what_is_under_way() {
    let _alone = alone();
    let limits = Limits {
        word: limit(60_000, 60_000),
        words: limit(60_000, 60_000),
        ..LIMITS
    };
    let (spelling, _folder) = with_limits(&[made("sk", "1", EXPLODES)], limits);
    wrong(&spelling, &["sk"], &["skola"]);
    let asked = spelling.clone();
    let endless = "a".repeat(39) + "q";
    let waiting = thread::spawn(move || check(&asked, &["sk"], &["skola", &endless, "knyha"]));
    thread::sleep(Duration::from_millis(500));
    let start = Instant::now();
    spelling.turn(false);
    assert!(start.elapsed() < Duration::from_secs(10));
    let (found, states) = waiting.join().expect("answered");
    assert_eq!(
        (found, states),
        (list(&["skola"]), vec![SpellState::NoWorker])
    );
    spelling.turn(true);
    assert_eq!(wrong(&spelling, &["sk"], &["knyha"]), ["knyha"]);
    assert_eq!(lock(&spelling.0.engine).restarts("sk"), 0);
}

/// The same numbers in every run.
struct Random(u64);

impl Random {
    fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % end as u64) as usize
    }
    fn bytes(&mut self, longest: usize) -> Vec<u8> {
        (0..self.below(longest + 1))
            .map(|_| self.below(256) as u8)
            .collect()
    }
    fn text(&mut self, longest: usize) -> String {
        const LETTERS: [&str; 24] = [
            "a",
            "á",
            "š",
            "S",
            "k",
            "o",
            "l",
            "ž",
            "-",
            "'",
            "’",
            ".",
            " ",
            "\n",
            "\0",
            "ш",
            "が",
            "\u{301}",
            "\u{202e}",
            "\u{200b}",
            "ß",
            "İ",
            "ǅ",
            "\u{1f52d}",
        ];
        (0..self.below(longest + 1))
            .map(|_| LETTERS[self.below(24)])
            .collect()
    }
}

/// What a broken or hostile app could write into the worker's input.
#[test]
fn twenty_thousand_random_requests_to_the_worker() {
    let _alone = alone();
    let mut random = Random(2027);
    let good = tabula_helper::frame(worker::LOAD, &[RULES.as_bytes(), WORDS.as_bytes()]);
    let mut worker = worker::Worker::default();
    let (mut answered, mut ended) = (0, 0);
    for _ in 0..20_000 {
        let kinds = [
            worker::LOAD,
            worker::CHECK,
            worker::EDITS,
            worker::SIMILAR,
            0,
            255,
        ];
        let kind = kinds[random.below(6)];
        let count = random.below(4);
        let parts: Vec<Vec<u8>> = (0..count)
            .map(|_| match random.below(3) {
                0 => random.bytes(60),
                _ => random.text(12).into_bytes(),
            })
            .collect();
        let parts: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
        let mut request = tabula_helper::frame(kind, &parts).split_off(4);
        if random.below(4) == 0 && !request.is_empty() {
            let at = random.below(request.len());
            request[at] = random.below(256) as u8;
            request.truncate(random.below(request.len() + 1));
        }
        let mut out = 0;
        if worker
            .answer(&request, &mut |bytes| out += bytes.len())
            .is_break()
        {
            // The process would end here, and the app start another.
            ended += 1;
            worker = worker::Worker::default();
            assert!(worker.answer(&good[4..], &mut |_| {}).is_continue());
        } else {
            answered += 1;
        }
        assert!(out < 1 << 20);
    }
    println!("answered {answered}, ended {ended}");
    assert!(answered > 1000 && ended > 1000);
}

/// The same through the app's side, with a real worker.
#[test]
fn twenty_thousand_random_questions_to_the_app() {
    let _alone = alone();
    let (spelling, _folder) = with(&[slovak()]);
    let mut random = Random(7);
    for round in 0..20_000 {
        let codes = ["sk", "cs", "none", "uk", "", "../sk", "sk\0"];
        let languages = list(&[
            codes[random.below(7) / 2 * random.below(3) % 7],
            codes[random.below(7)],
        ]);
        match random.below(20) {
            0 => drop(spelling.suggest(&languages, &random.text(10))),
            1 => drop(spelling.ignore(&random.text(10))),
            2 => drop(spelling.status()),
            3 => spelling.packs().cancel(&languages[0]),
            4 => assert!(!spelling.packs().install(&languages[0])),
            _ => {
                let words: Vec<String> = (0..random.below(6)).map(|_| random.text(8)).collect();
                let found = spelling.check(&languages, &words, &Accepted::default());
                assert_eq!(found.states.len(), 2, "round {round}");
                assert!(found.wrong.iter().all(|&at| (at as usize) < words.len()));
            }
        }
    }
    assert_eq!(
        wrong(&spelling, &["sk"], &["skolla"]),
        ["skolla"],
        "still there"
    );
    assert_eq!(lock(&spelling.0.engine).restarts("sk"), 0);
}

// ---- packs ----

struct Host {
    server: Server,
    folder: TempDir,
    offer: String,
}

impl Host {
    fn of(pack: &Pack) -> Self {
        let host = Host {
            server: Server::start(),
            folder: tempfile::tempdir().expect("folder"),
            offer: catalogue(std::slice::from_ref(pack)),
        };
        host.put(pack);
        host
    }
    fn put(&self, pack: &Pack) {
        for (name, bytes) in &pack.files {
            self.server
                .set(&path(pack, name), Answer::File(bytes.clone()));
        }
    }
    fn open(&self) -> Spelling {
        let site = Site::of_test(self.server.url("/packs"), &self.offer);
        open(self.folder.path(), site, LIMITS)
    }
    /// Fetches Slovak and waits for the end.
    fn fetch(&self, spelling: &Spelling) -> PackView {
        assert!(spelling.packs().install("sk"));
        wait("download", || {
            view(spelling, "sk").state != PackState::Downloading
        });
        view(spelling, "sk")
    }
    /// Every file below the packs' folder.
    fn files(&self) -> Vec<String> {
        fn walk(folder: &Path, files: &mut Vec<String>) {
            for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
                match entry.file_type().expect("type").is_dir() {
                    true => walk(&entry.path(), files),
                    false => files.push(entry.path().to_string_lossy().replace('\\', "/")),
                }
            }
        }
        let mut files = Vec::new();
        walk(self.folder.path(), &mut files);
        let root = self.folder.path().to_string_lossy().replace('\\', "/") + "/";
        files.sort();
        files.iter().map(|file| file.replace(&root, "")).collect()
    }
}

fn path(pack: &Pack, name: &str) -> String {
    format!("/packs/{}-{}-{name}", pack.language, pack.version)
}

const WHOLE: [&str; 4] = [
    "sk/1/LICENSE.txt",
    "sk/1/manifest.json",
    "sk/1/sk.aff",
    "sk/1/sk.dic",
];

#[test]
fn nothing_is_fetched_until_the_student_asks_for_it() {
    let _alone = alone();
    let host = Host::of(&slovak());
    let spelling = host.open();
    assert_eq!(
        check(&spelling, &["sk"], &["skola"]),
        (vec![], vec![SpellState::NoPack])
    );
    spelling.suggest(&list(&["sk"]), "skola");
    spelling.turn(false);
    spelling.turn(true);
    let before = view(&spelling, "sk");
    assert_eq!(before.state, PackState::Offered);
    assert_eq!(before.bytes, Some((RULES.len() + WORDS.len() + 4) as u64));
    assert!(
        host.server.requests().is_empty(),
        "typing and looking fetch nothing"
    );

    let after = host.fetch(&spelling);
    assert_eq!((after.state, after.error), (PackState::Ready, None));
    assert_eq!(after.licence.as_deref(), Some("MPL-2.0"));
    assert_eq!(
        after.source.as_deref(),
        Some("https://example.org/dictionary")
    );
    assert_eq!(host.files(), WHOLE);
    assert_eq!(wrong(&spelling, &["sk"], &["skola", "škola"]), ["skola"]);
    let asked = host.server.requests();
    assert_eq!(asked.len(), 4);
    let header = asked.join("\n").to_lowercase();
    assert!(!header.contains("cookie") && !header.contains("skola"));
    // Again: it is here already.
    assert!(spelling.packs().install("sk"));
    assert_eq!(host.server.requests().len(), 4);
    // And after a restart, with nothing but the folder.
    let again = open(host.folder.path(), none(), LIMITS);
    assert_eq!(wrong(&again, &["sk"], &["skola"]), ["skola"]);

    assert_eq!(spelling.remove("sk"), Ok(()));
    assert!(host.files().is_empty());
    assert_eq!(
        check(&spelling, &["sk"], &["skola"]),
        (vec![], vec![SpellState::NoPack])
    );
    assert_eq!(view(&spelling, "sk").state, PackState::Offered);
}

#[test]
fn this_build_has_no_address_and_says_so() {
    let _alone = alone();
    let folder = tempfile::tempdir().expect("folder");
    let spelling = Spelling::open(
        folder.path().join("dictionaries"),
        true,
        Site::of_this_build(None),
    );
    let status = spelling.status();
    assert!(!status.is_hosted);
    assert_eq!(status.packs.len(), LANGUAGES.len());
    for pack in &status.packs {
        assert_eq!(pack.state, PackState::NotOffered);
        assert!(!spelling.packs().install(&pack.language));
    }
    assert!(
        !folder.path().join("dictionaries").exists(),
        "looking writes nothing"
    );
}

#[test]
fn whatever_the_host_sends_instead_is_refused_and_leaves_no_pack() {
    let _alone = alone();
    use PackError::*;
    let good = slovak();
    let dic = good.files["sk.dic"].clone();
    let mut other = dic.clone();
    other[3] ^= 1;
    let far = "https://example.invalid/sk.dic".to_owned();
    let ftp = "file:///C:/Windows/win.ini".to_owned();
    for (name, answer, error) in [
        ("sk.dic", Answer::File(other), Damaged),
        ("sk.dic", Answer::File(dic[1..].to_vec()), Damaged),
        ("sk.dic", Answer::File([&dic[..], b"x"].concat()), Server),
        ("sk.dic", Answer::File(vec![]), Damaged),
        // However small it was announced: it ends at one byte too many.
        ("sk.dic", Answer::Endless, Server),
        ("sk.dic", Answer::Status(500), Server),
        ("sk.dic", Answer::Status(404), Server),
        ("sk.dic", Answer::Redirect(ftp), Server),
        ("sk.dic", Answer::Redirect(far), Offline),
        (MANIFEST, Answer::Endless, Server),
        (MANIFEST, Answer::File(b"{}".to_vec()), Damaged),
        (MANIFEST, Answer::File(vec![b' '; 70_000]), Server),
    ] {
        let host = Host::of(&good);
        host.server.set(&path(&good, name), answer);
        let spelling = host.open();
        let found = host.fetch(&spelling);
        assert_eq!(
            (found.state, found.error),
            (PackState::Offered, Some(error)),
            "{name}"
        );
        assert_eq!(
            check(&spelling, &["sk"], &["skola"]).1,
            [SpellState::NoPack]
        );
        assert!(!host.files().iter().any(|file| file.starts_with("sk/1/")));

        // What was whole is not fetched again.
        host.put(&good);
        assert_eq!(host.fetch(&spelling).state, PackState::Ready);
        assert_eq!(host.files(), WHOLE);
        if name != MANIFEST {
            assert_eq!(host.server.hits(&path(&good, "sk.aff")), 1);
        }
    }
}

/// Security software can hand on a cut answer as if it were whole, so the reason differs from computer to computer.
#[test]
fn a_cut_answer_is_no_pack() {
    let _alone = alone();
    let good = slovak();
    let host = Host::of(&good);
    let cut = Answer::Cut(good.files["sk.dic"].clone(), 5);
    host.server.set(&path(&good, "sk.dic"), cut);
    let found = host.fetch(&host.open());
    assert_eq!(found.state, PackState::Offered);
    assert!(matches!(
        found.error,
        Some(PackError::Server | PackError::Damaged)
    ));
}

/// The right hash does not make a pack good: whoever can change the catalogue could sign the app as well, but a mistake in
/// our own tool must not write outside the folder or stop the app either.
#[test]
fn a_pack_with_the_right_hashes_can_still_be_refused() {
    let _alone = alone();
    let bad_rules = ("SET UTF-8\nSFX A Y 4294967295\nSFX A 0 a .\n", WORDS);
    // Larger than the worker may become, from less than 20 MB.
    #[cfg(windows)]
    let many: String = (0..1_600_000).map(|n| format!("w{n}\n")).collect();
    #[cfg(windows)]
    let greedy = format!("1600000\n{many}");
    for (rules, words) in [
        bad_rules,
        ("FLAG what", WORDS),
        ("", "many\na\n"),
        ("\u{0}", ""),
        // Refused by the limits of the system, which exist on Windows only so far (KI-46). Elsewhere it would be loaded.
        #[cfg(windows)]
        ("SET UTF-8\n", &greedy),
    ] {
        let pack = made("sk", "1", (rules, words));
        let limits = Limits {
            load: limit(1_500, 20_000),
            ..LIMITS
        };
        let host = Host::of(&pack);
        let site = Site::of_test(host.server.url("/packs"), &host.offer);
        let spelling = open(host.folder.path(), site, limits);
        let found = host.fetch(&spelling);
        assert_eq!(
            (found.state, found.error),
            (PackState::Offered, Some(PackError::Damaged)),
            "{rules}"
        );
        assert!(host.files().is_empty());
    }
    for name in [
        "../../evil.txt",
        "..\\evil.txt",
        "C:/evil.txt",
        "evil.exe",
        "nul.txt",
    ] {
        let mut files = slovak().files;
        files.remove(MANIFEST);
        files.insert(name.to_owned(), b"evil".to_vec());
        let pack = pack("sk", "1", "MPL-2.0", "https://example.org", files);
        let host = Host::of(&pack);
        let found = host.fetch(&host.open());
        assert_eq!(found.error, Some(PackError::Damaged), "{name}");
        assert_eq!(host.server.requests().len(), 1, "only the manifest");
        assert!(host.files().is_empty());
    }
}

#[test]
fn a_damaged_pack_is_reported_and_used_no_more() {
    let _alone = alone();
    let pack = slovak();
    let host = Host::of(&pack);
    let spelling = host.open();
    host.fetch(&spelling);
    // Changed behind the app's back, while no worker holds it.
    let file = host.folder.path().join("sk/1/sk.dic");
    std::fs::write(&file, WORDS.replace("pero", "peru")).expect("write");
    assert_eq!(
        check(&spelling, &["sk"], &["skola"]),
        (vec![], vec![SpellState::Damaged])
    );
    assert_eq!(view(&spelling, "sk").state, PackState::Damaged);
    assert!(host.files().is_empty(), "a wrong file is deleted");
    assert_eq!(
        check(&spelling, &["sk"], &["skola"]).1,
        [SpellState::Damaged]
    );
    // Settings offers it again.
    assert_eq!(host.fetch(&spelling).state, PackState::Ready);
    assert_eq!(wrong(&spelling, &["sk"], &["skola"]), ["skola"]);

    // Whole, but it cannot be loaded: it came in some other way.
    let (spelling, folder) = with(&[made("sk", "1", ("FLAG what", WORDS))]);
    assert_eq!(
        check(&spelling, &["sk"], &["skola"]),
        (vec![], vec![SpellState::Damaged])
    );
    assert_eq!(view(&spelling, "sk").state, PackState::Damaged);
    assert_eq!(spelling.remove("sk"), Ok(()));
    assert!(!folder.path().join("sk").exists());
}

#[test]
fn a_download_shows_how_far_it_is_and_can_be_stopped() {
    let _alone = alone();
    let pack = slovak();
    let host = Host::of(&pack);
    let slow = Answer::Stall(pack.files["sk.dic"].clone(), 20);
    host.server.set(&path(&pack, "sk.dic"), slow);
    let spelling = host.open();
    assert!(spelling.packs().install("sk"));
    assert!(spelling.packs().install("sk"), "twice is once");
    let before = (RULES.len() + 4) as u64;
    wait("progress", || {
        view(&spelling, "sk").done_bytes >= Some(before)
    });
    let half = view(&spelling, "sk");
    assert!(half.state == PackState::Downloading && half.done_bytes < half.bytes);
    spelling.packs().cancel("sk");
    let stopped = view(&spelling, "sk");
    assert_eq!((stopped.state, stopped.error), (PackState::Offered, None));
    assert_eq!(
        check(&spelling, &["sk"], &["skola"]).1,
        [SpellState::NoPack]
    );
    host.put(&pack);
    assert_eq!(host.fetch(&spelling).state, PackState::Ready);
    assert_eq!(host.server.hits(&path(&pack, "sk.aff")), 1);
    assert_eq!(host.files(), WHOLE);

    // Taken away while it comes.
    let slow = Answer::Stall(pack.files["sk.dic"].clone(), 20);
    spelling.remove("sk").expect("removed");
    host.server.set(&path(&pack, "sk.dic"), slow);
    assert!(spelling.packs().install("sk"));
    thread::sleep(Duration::from_millis(300));
    spelling.remove("sk").expect("removed");
    thread::sleep(Duration::from_millis(300));
    assert!(host.files().is_empty());
}

#[test]
fn a_newer_pack_replaces_the_old_one_only_when_it_is_whole() {
    let _alone = alone();
    let newer = made("sk", "2", (RULES, &WORDS.replace("pero", "perá")));
    let host = Host::of(&newer);
    put(host.folder.path(), &slovak());
    let spelling = host.open();
    let found = view(&spelling, "sk");
    assert_eq!(
        (found.state, found.version.as_deref()),
        (PackState::Ready, Some("1"))
    );
    assert!(found.update_bytes.is_some());
    let words = ["pero", "perá"];
    assert_eq!(wrong(&spelling, &["sk"], &words), ["perá"]);

    host.server
        .set(&path(&newer, "sk.dic"), Answer::Status(500));
    assert_eq!(host.fetch(&spelling).error, Some(PackError::Server));
    assert_eq!(
        wrong(&spelling, &["sk"], &words),
        ["perá"],
        "the old one goes on"
    );

    host.put(&newer);
    let found = host.fetch(&spelling);
    assert_eq!(
        (found.version.as_deref(), found.update_bytes),
        (Some("2"), None)
    );
    assert_eq!(
        wrong(&spelling, &["sk"], &words),
        ["pero"],
        "at once, without a restart"
    );
    assert!(host.files().iter().all(|file| file.starts_with("sk/2/")));
}

// ---- the real packs ----

/// Needs `tools/dictionaries/fetch.sh`. In a release build: the numbers of the reply of N11.
/// `cargo test --release -p tabula-desktop --lib the_real_packs -- --ignored --nocapture`
#[test]
#[ignore]
fn the_real_packs_work_and_this_is_how_long_it_takes() {
    let _alone = alone();
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tools/dictionaries/sources");
    let notes = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../spikes/spell/texts");
    let folder = tempfile::tempdir().expect("folder");
    for recipe in RECIPES {
        let from = sources.join(recipe.language);
        let pack = tabula_dictionaries::make(recipe, |name| std::fs::read(from.join(name)));
        let pack = pack.expect("run fetch.sh");
        assert_eq!(pack.offer["manifestSha256"], sha256(&pack.files[MANIFEST]));
        put(folder.path(), &pack);
    }
    let spelling = open(folder.path(), none(), LIMITS);
    let own = Accepted::default();
    let timed = |work: &mut dyn FnMut()| {
        let start = Instant::now();
        work();
        start.elapsed().as_secs_f64() * 1e3
    };
    for recipe in RECIPES {
        let languages = list(&[recipe.language]);
        let read = |what: &str| {
            let text =
                std::fs::read_to_string(notes.join(format!("{}-{what}.txt", recipe.language)));
            text.expect("text")
        };
        let words = |text: &str| -> Vec<String> {
            let parts = text.split(|c: char| !c.is_alphanumeric());
            parts
                .filter(|word| !word.is_empty())
                .map(str::to_owned)
                .collect()
        };
        let right = words(&read("right"));
        let first =
            timed(&mut || assert_eq!(spelling.check(&languages, &right[..1], &own).wrong, [0; 0]));
        assert_eq!(
            spelling.check(&languages, &right, &own).wrong,
            [0; 0],
            "{}",
            recipe.language
        );
        let note = words(&read("note"));
        // As the commands do it, with the texts of the bridge.
        let ask = |words: &[String]| {
            let sent = serde_json::to_string(words).expect("JSON");
            let words: Vec<String> = serde_json::from_str(&sent).expect("JSON");
            serde_json::to_string(&spelling.check(&languages, &words, &own)).expect("JSON")
        };
        let spread = |mut times: Vec<f64>| {
            times.sort_by(f64::total_cmp);
            let at = |share: f64| times[((times.len() - 1) as f64 * share) as usize];
            format!(
                "p50 {:.2}, p95 {:.2}, worst {:.2} ms",
                at(0.5),
                at(0.95),
                at(1.0)
            )
        };
        let blocks = note.chunks(40).cycle().take(200);
        let block = spread(
            blocks
                .map(|block| timed(&mut || drop(ask(block))))
                .collect(),
        );
        let one = spread(
            note.chunks(1)
                .take(400)
                .map(|one| timed(&mut || drop(ask(one))))
                .collect(),
        );
        let all = timed(&mut || drop(ask(&note[..note.len().min(MAX_WORDS)])));
        let marked = spelling.check(&languages, &note, &own).wrong.len();
        let typos = read("typos");
        let typos: Vec<Vec<&str>> = typos
            .lines()
            .map(|line| line.split(' ').collect())
            .collect();
        let mut hits = 0;
        let times = typos.iter().map(|typo| {
            timed(&mut || {
                let found = spelling.suggest(&languages, typo[1]).words;
                hits += usize::from(found.iter().any(|word| word == typo[2]));
            })
        });
        let times = spread(times.collect());
        let memory = {
            let mut engine = lock(&spelling.0.engine);
            engine
                .worker(recipe.language)
                .expect("running")
                .most_memory()
                >> 20
        };
        println!(
            "{}: first answer {first:.0} ms; one word {one}; 40 words {block}; whole note ({} words, {marked} marked) {all:.0} ms; \
             suggestions {times}, intended word among five {hits} of {}; at most {memory} MiB",
            recipe.language,
            note.len(),
            typos.len(),
        );
    }
}

// ---- added by the independent review (docs/reviews/2027-01-01-spell-part1.md) ----

/// Was finding R1: the list of killers forgot the oldest, also if it still ran. Then the worker held the program file when an update
/// wanted to replace it.
#[test]
fn review_stop_ends_every_worker_however_many_came_before() {
    let _alone = alone();
    let other = made("cs", "1", ("SET UTF-8\n", "1\nx\n"));
    let (spelling, _folder) = with(&[slovak(), other]);
    for _ in 0..20 {
        wrong(&spelling, &["sk"], &["skola"]); // in use all the time, so always the same worker
        wrong(&spelling, &["cs"], &["a"]);
        lock(&spelling.0.engine).end("cs"); // as after five idle minutes, or a late suggestion
    }
    spelling.stop();
    let mut engine = lock(&spelling.0.engine);
    let helper = engine.worker("sk").expect("in the list");
    assert!(!helper.is_running(), "it still runs after stop()");
}

/// Was finding R4: the compiled-in hash counted at the download only.
#[test]
fn review_a_pack_of_the_offered_version_must_be_the_offered_one() {
    let _alone = alone();
    let host = Host::of(&slovak());
    // Another program put its own pack there, under the offered version and with a manifest that fits.
    put(host.folder.path(), &made("sk", "1", (RULES, "1\nskola\n")));
    let spelling = host.open();
    assert_ne!(view(&spelling, "sk").state, PackState::Ready);
}

/// Every word stays under its own limit, and together they hold the checker for minutes. Needs `fetch.sh`; prints.
#[test]
#[ignore]
fn review_many_slow_words_hold_the_checker() {
    let _alone = alone();
    let (spelling, _folder) = with(&[real("de")]);
    let stem = "bulletin".repeat(5);
    let words: Vec<String> = (0..20)
        .map(|n| format!("{}{}q", &stem[..38], char::from(b'a' + n)))
        .collect();
    let start = Instant::now();
    let found = spelling.check(&list(&["de"]), &words, &Accepted::default());
    let took = start.elapsed();
    println!(
        "{} words: {took:?}, {:?}; {MAX_WORDS} words would take {:?}",
        words.len(),
        found.states,
        took * (MAX_WORDS / words.len()) as u32
    );
}

fn real(language: &str) -> Pack {
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tools/dictionaries/sources");
    let recipe = RECIPES.iter().find(|recipe| recipe.language == language);
    let read = |name: &str| std::fs::read(sources.join(language).join(name));
    tabula_dictionaries::make(recipe.expect("recipe"), read).expect("run fetch.sh")
}

/// The words of the trial's review against the packs as they are built now. Needs `fetch.sh`; prints.
#[test]
#[ignore]
fn review_words_of_the_trial() {
    let _alone = alone();
    let (spelling, _folder) = with(&[real("sk"), real("cs")]);
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../spikes/spell");
    let source = std::fs::read_to_string(source.join("tests/review.rs")).expect("the trial");
    for (language, name) in [
        ("sk", "SK_HARD"),
        ("sk", "SK_EVERYDAY"),
        ("sk", "SK_BARE"),
        ("cs", "CS_HARD"),
        ("cs", "CS_EVERYDAY"),
        ("cs", "CS_BARE"),
    ] {
        let start = source.split(&format!("const {name}: &str = ")).nth(1);
        let text = start.and_then(|text| text.split('"').nth(1)).expect(name);
        let words: Vec<&str> = text.split_whitespace().collect();
        let refused = wrong(&spelling, &[language], &words);
        let accepted = words
            .iter()
            .filter(|word| !refused.iter().any(|found| found == *word));
        match name.ends_with("BARE") {
            true => println!("{name}: accepted {:?}", accepted.collect::<Vec<_>>()),
            false => println!("{name}: refused {refused:?} of {}", words.len()),
        }
    }
    // A full stop is tried as well. Does that let wrong words through?
    let short = [
        "ap", "atd", "napr", "tzv", "str", "tj", "mal", "sko", "zac", "uc", "pr", "ul",
    ];
    for language in ["sk", "cs"] {
        println!(
            "{language}, short: refused {:?}",
            wrong(&spelling, &[language], &short)
        );
    }
}

/// "Off", or "Remove" for another language, while a dictionary is being loaded: that one is not to blame.
#[test]
fn review_switching_off_while_a_dictionary_loads_does_not_call_it_damaged() {
    interrupted_loads_are_no_damage(|spelling| {
        spelling.turn(false);
        spelling.turn(true);
    });
}

#[test]
fn removing_another_pack_while_a_dictionary_loads_does_not_call_it_damaged() {
    interrupted_loads_are_no_damage(|spelling| spelling.remove("cs").expect("removed"));
}

fn interrupted_loads_are_no_damage(interrupt: impl Fn(&Spelling)) {
    let _alone = alone();
    let many: String = (0..300_000).map(|n| format!("w{n}\n")).collect();
    let large = format!("300000\n{many}");
    let mut bad = Vec::new();
    for delay in (40..800).step_by(80) {
        let (spelling, _folder) = with(&[made("sk", "1", ("SET UTF-8\n", &large))]);
        let asked = spelling.clone();
        let waiting = thread::spawn(move || check(&asked, &["sk"], &["skola"]).1);
        thread::sleep(Duration::from_millis(delay)); // one of them meets the loading
        interrupt(&spelling);
        let first = waiting.join().expect("answered");
        let next = check(&spelling, &["sk"], &["skola"]).1;
        println!("after {delay} ms: {first:?}, then {next:?}");
        bad.extend(
            next.into_iter()
                .filter(|state| *state != SpellState::Checked),
        );
    }
    assert!(bad.is_empty(), "{bad:?}");
}
