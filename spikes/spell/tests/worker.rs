//! Failure paths, with a dictionary of four words made here. No download is needed.
#[path = "../src/driver.rs"]
mod driver;
#[allow(dead_code)]
#[path = "../src/worker.rs"]
mod worker;

use driver::*;
use std::time::{Duration, Instant};

const AFF: &str = "SET UTF-8\nTRY abc\n";
const DIC: &str = "4\nškola\nžiak\nkniha\npero\n";
// issue #22 of spellbook, cases 1 and 3, in few letters
const OVERFLOWS: (&str, &str) = ("COMPOUNDFLAG A\nSIMPLIFIEDTRIPLE\nCOMPOUNDMIN 1\n", "2\na/A\nškola\n");
const EXPLODES: (&str, &str) = ("COMPOUNDFLAG A\nCOMPOUNDMIN 1\n", "4\na/A\naa/A\naaa/A\nškola\n");

fn program() -> std::path::PathBuf {
    env!("CARGO_BIN_EXE_spell-spike").into()
}
fn checker((aff, dic): (&str, &str)) -> Checker {
    let (checker, load) = Checker::new(program(), aff.into(), dic.into());
    assert!(matches!(load, Load::Ready(_)), "{load:?}");
    checker
}
fn check(c: &mut Checker, words: &[&str]) -> Vec<u8> {
    c.check(&words.iter().map(|w| w.as_bytes()).collect::<Vec<_>>())
}

#[test]
fn checks_and_suggests() {
    let mut c = checker((AFF, DIC));
    assert_eq!(check(&mut c, &["škola", "skola", "žiak"]), [1, 0, 1]);
    assert_eq!(c.suggest("knih".as_bytes()).unwrap(), ["kniha"]);
    assert_eq!(c.check(&[]), []);
}

#[test]
fn odd_words_are_skipped_not_checked() {
    let mut c = checker((AFF, DIC));
    let long = "š".repeat(41);
    assert_eq!(c.check(&[b"\xff\xfe", b"", b"a\0b", long.as_bytes(), "škola".as_bytes()]), [2, 2, 2, 2, 1]);
    assert_eq!(c.suggest(b"\xff"), Some(vec![]));
    assert!(c.log.is_empty());
}

#[test]
fn a_word_that_overflows_the_stack_costs_only_itself() {
    let mut c = checker(OVERFLOWS);
    assert_eq!(check(&mut c, &["škola", "aab", "škola"]), [1, UNCHECKED, 1]);
    assert!(c.log[0].starts_with("Died"), "{:?}", c.log);
    // not sent again
    assert_eq!(check(&mut c, &["aab", "škola"]), [UNCHECKED, 1]);
    assert_eq!(c.log.len(), 1);
}

#[test]
fn a_word_that_takes_for_ever_is_stopped_in_time() {
    let mut c = checker(EXPLODES);
    let word = "a".repeat(39) + "q";
    let start = Instant::now();
    assert_eq!(check(&mut c, &["škola", &word, "škola"]), [1, UNCHECKED, 1]);
    assert!(start.elapsed() < WORD_LIMIT * PATIENCE + Duration::from_secs(1));
    assert!(c.log[0].starts_with("Late"), "{:?}", c.log);
}

#[test]
fn after_three_restarts_in_a_minute_it_pauses_and_still_answers() {
    let mut c = checker(OVERFLOWS);
    assert_eq!(check(&mut c, &["aab", "aabb", "aabbb", "škola", "aaab", "škola"]), [3, 3, 3, 1, 3, 3]);
    assert!(c.log[3].ends_with("paused"), "{:?}", c.log);
    assert_eq!(check(&mut c, &["škola"]), [UNCHECKED]);
    assert_eq!(c.suggest(b"skola"), None);
}

#[test]
fn hang_panic_overflow_and_memory_are_noticed() {
    for (kind, fault) in [(b'H', Fault::Late), (b'X', Fault::Died), (b'O', Fault::Died), (b'M', Fault::Died), (b'?', Fault::Died)] {
        let mut w = Worker::start(&program()).unwrap();
        w.send(kind, &[]);
        let limit = if kind == b'H' { Duration::from_millis(300) } else { Duration::from_secs(10) };
        assert_eq!(w.reply(limit), Err(fault), "{}", kind as char);
        #[cfg(windows)]
        assert!(w.memory()[3] <= MEMORY_CAP);
    }
}

#[test]
fn a_full_pipe_to_a_hung_worker_does_not_block() {
    let mut w = Worker::start(&program()).unwrap();
    w.send(b'H', &[]);
    let start = Instant::now();
    w.send(b'C', &[&vec![b'a'; 8 << 20]]);
    assert_eq!(w.reply(Duration::from_millis(200)), Err(Fault::Late));
    drop(w);
    assert!(start.elapsed() < Duration::from_secs(2));
}

#[test]
fn the_worker_ends_when_its_input_closes() {
    assert!(Worker::start(&program()).unwrap().close());
}

#[test]
fn damaged_dictionaries_are_refused() {
    for (aff, dic) in [(&b"SET UTF-8"[..], &b""[..]), (b"\xff", b"1\na"), (b"FLAG nonsense", b"1\na"), (b"", b"many\na")] {
        let (mut c, load) = Checker::new(program(), aff.into(), dic.into());
        assert!(matches!(load, Load::Damaged(_)), "{load:?}");
        assert_eq!(check(&mut c, &["a"]), [UNCHECKED]);
    }
}

/// Late or crashed suggestions never change which words are marked, however many there are.
#[test]
fn suggestions_that_fail_change_no_mark() {
    let words = ["skola", "zak", "knha", "perro", "abc", "škola"];
    let mut c = checker((AFF, DIC));
    let marks = check(&mut c, &words);
    assert_eq!(marks, [0, 0, 0, 0, 0, 1]);
    c.suggest_limit = Duration::ZERO;
    for w in &words[..5] {
        assert_eq!(c.suggest(w.as_bytes()), None);
        assert_eq!(check(&mut c, &words), marks);
    }
    assert_eq!(c.log.len(), 5);
    // the same by a crash: issue 22 of spellbook, case 2
    let mut c = checker(("ICONV 1\nICONV a -a\n", "1\npero\n"));
    let marks = check(&mut c, &["xay", "pero"]);
    c.suggest_limit = Duration::from_secs(5);
    assert_eq!(c.suggest(b"xay"), None);
    assert_eq!(check(&mut c, &["xay", "pero"]), marks);
    assert_eq!(marks, [0, 1]);
}
