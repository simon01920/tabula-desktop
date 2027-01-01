//! Added by the independent review (docs/reviews/2027-01-01-spell-trial.md). The ignored ones need `fetch.sh` and `pack`:
//! `cargo test --release --test review -- --ignored --nocapture --test-threads 1`. They print; the review reads the numbers.
#[path = "../src/driver.rs"]
mod driver;
#[allow(dead_code)]
#[path = "../src/worker.rs"]
mod worker;

use driver::*;
use std::io::Write;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const SMALL: (&str, &str) = ("SET UTF-8\nTRY abc\n", "4\nškola\nžiak\nkniha\npero\n");

fn program() -> std::path::PathBuf {
    env!("CARGO_BIN_EXE_spell-spike").into()
}
fn checker(aff: &[u8], dic: &[u8]) -> Checker {
    let (checker, load) = Checker::new(program(), aff.into(), dic.into());
    assert!(matches!(load, Load::Ready(_)), "{load:?}");
    checker
}
fn pack(lang: &str) -> Checker {
    let read = |end| std::fs::read(format!("target/packs/{lang}/a.{end}")).expect("run `pack` first");
    checker(&read("aff"), &read("dic"))
}
fn states(c: &mut Checker, words: &[&str]) -> Vec<u8> {
    c.check(&words.iter().map(|w| w.as_bytes()).collect::<Vec<_>>())
}

#[test]
fn review_a_word_of_a_megabyte_is_skipped() {
    let mut c = checker(SMALL.0.as_bytes(), SMALL.1.as_bytes());
    let long = "š".repeat(1 << 19);
    let start = Instant::now();
    assert_eq!(states(&mut c, &["škola", &long, "škola"]), [1, 2, 1]);
    assert_eq!(c.suggest(long.as_bytes()), Some(vec![]));
    assert!(c.log.is_empty());
    println!("1 MiB word: {:?}", start.elapsed());
}

#[test]
fn review_a_hundred_thousand_words_in_one_request() {
    let mut c = checker(SMALL.0.as_bytes(), SMALL.1.as_bytes());
    let list: Vec<&[u8]> = ["škola".as_bytes(), b"skola", b"\xff\xfe"].into_iter().cycle().take(100_000).collect();
    let start = Instant::now();
    let found = c.check(&list);
    println!("100,000 words: {:?}", start.elapsed());
    assert_eq!(found.len(), 100_000);
    assert!(found.chunks(3).all(|s| s == &[1, 0, 2][..s.len()]));
    assert!(c.log.is_empty());
}

/// A frame that announces more than it brings: the worker sleeps, so its processor time never reaches the limit, and
/// only the outer bound (ten times as long) ends the wait. The worker goes when its input closes.
#[test]
fn review_a_request_that_never_ends_waits_ten_times_the_limit() {
    let limit = Duration::from_millis(200);
    let mut idle = Worker::start(&program()).unwrap();
    let start = Instant::now();
    assert_eq!(idle.reply(limit), Err(Fault::Late));
    println!("sleeping worker, limit {limit:?}: given up after {:?}", start.elapsed());
    assert!(start.elapsed() >= limit * (PATIENCE - 1));

    let mut raw = raw();
    raw.stdin.as_mut().unwrap().write_all(b"\0\0\0\x02C\x05\0\0\0ab").unwrap(); // 32 MiB announced, 7 bytes sent
    std::thread::sleep(Duration::from_millis(300));
    assert!(raw.try_wait().unwrap().is_none());
    assert_eq!(raw.wait_with_output().unwrap().stdout, b""); // closes the input first
}

/// The worker without the driver, its error output kept.
fn raw() -> Child {
    Command::new(program()).arg(WORKER_ARG).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap()
}

#[test]
#[cfg(windows)]
fn review_a_frame_of_empty_words_stays_under_the_cap() {
    let mut w = Worker::start(&program()).unwrap();
    let none: &[u8] = b"";
    w.send(b'X', &vec![none; 11_000_000]); // 44 MB frame, 176 MB of slices, then the test panic
    assert_eq!(w.reply(Duration::from_secs(20)), Err(Fault::Died));
    println!("private peak {} MiB", w.memory()[3] >> 20);
    assert!(w.memory()[3] <= MEMORY_CAP);
}

/// Rules made to explode. Whatever happens, every word gets a state and the good word works before and after.
#[test]
fn review_rules_that_explode_are_contained() {
    let a = "a".repeat(39) + "q";
    let many = |n: usize, line: &dyn Fn(usize) -> String| (0..n).map(line).collect::<String>();
    let cases = [
        (
            "COMPOUNDRULE of stars",
            "COMPOUNDMIN 1\nCOMPOUNDRULE 1\nCOMPOUNDRULE A*A*A*A*A*A*A*B\n".to_string(),
            "4\na/A\naa/A\nb/B\nškola\n".to_string(),
        ),
        ("BREAK on every letter", "BREAK 3\nBREAK a\nBREAK aa\nBREAK aaa\n".into(), "2\nškola\nb\n".into()),
        ("REP that doubles", "REP 2\nREP a aa\nREP aa aaaa\n".into(), "2\nškola\nb\n".into()),
        (
            "20,000 suffixes that all strip nothing",
            format!("SFX A Y 20000\n{}", many(20_000, &|n| format!("SFX A 0 a{}/A .\n", "a".repeat(n % 9)))),
            "2\na/A\nškola\n".into(),
        ),
        ("MAP of all letters", "MAP 1\nMAP aábcdefghijklmnopq\n".into(), "2\naaaaaaaaab\nškola\n".into()),
    ];
    for (name, rules, dic) in cases {
        let start = Instant::now();
        let (mut c, load) = Checker::new(program(), format!("SET UTF-8\nTRY abc\n{rules}").into(), dic.into());
        if !matches!(load, Load::Ready(_)) {
            println!("{name}: {load:?}");
            continue;
        }
        let found = states(&mut c, &["škola", &a, "škola"]);
        let suggested = c.suggest(a.as_bytes()).is_some();
        println!("{name}: {found:?}, suggestions {suggested}, {:?}, {:?}", start.elapsed(), c.log);
        assert_eq!((found[0], found[2]), (1, 1), "{name}");
        assert_eq!(states(&mut c, &["škola"]), [1], "{name}");
    }
}

/// Was the finding F4 (the word came back as unchecked); fixed since.
#[test]
fn review_late_suggestions_leave_the_mark_on_a_wrong_word() {
    let mut c = checker(SMALL.0.as_bytes(), SMALL.1.as_bytes());
    assert_eq!(states(&mut c, &["skola"]), [0]);
    c.suggest_limit = Duration::ZERO;
    assert_eq!(c.suggest(b"skola"), None);
    assert_eq!(states(&mut c, &["skola"]), [0]);
}

#[cfg(windows)]
mod pause {
    use std::ffi::c_void;
    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn NtSuspendProcess(process: *mut c_void) -> i32;
        fn NtResumeProcess(process: *mut c_void) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, id: u32) -> *mut c_void;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }
    /// Our own worker stands still for a while, as on a computer with no processor to spare.
    pub fn for_ms(id: u32, ms: u64) {
        unsafe {
            let p = OpenProcess(0x0800, 0, id);
            assert!(!p.is_null());
            NtSuspendProcess(p);
            std::thread::sleep(std::time::Duration::from_millis(ms));
            NtResumeProcess(p);
            CloseHandle(p);
        }
    }
}

/// Was the finding F3 (4 of 600): the payload got only what the clock had left after the length. Fixed since.
#[test]
#[ignore]
#[cfg(windows)]
fn review_a_worker_that_waited_is_not_killed() {
    // 600 requests to eight workers at once
    let ends: Vec<char> = ('a'..='z').chain("áäčďéíľňóôšťúýžĺŕěřůöüőűąęćśźżłńđçñàèâêî".chars()).take(60).collect();
    let runs: Vec<_> = ends.chunks(8).map(|ends| ends.to_vec()).map(|ends| std::thread::spawn(move || waited(&ends))).collect();
    let (asked, killed) = runs.into_iter().map(|r| r.join().unwrap()).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    println!("asked {asked}, healthy workers killed {killed}");
    assert_eq!((asked, killed), (600, 0));
}

#[cfg(windows)]
fn waited(ends: &[char]) -> (u32, u32) {
    let mut c = pack("sk-repaired");
    // These words need about 30 ms of work, on a full computer up to 200 (seen in the log): far enough below the limit.
    c.suggest_limit = Duration::from_millis(400);
    c.edits_only = true;
    let (mut asked, mut killed) = (0, 0);
    for end in ends {
        for w in ["ucitelka", "cvicenie", "pisomka", "skuska", "trojuholnik", "kyslik", "rychlost", "napatie", "storocie", "nedela"] {
            let id = c.worker().expect("alive").id();
            let pause = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(5));
                pause::for_ms(id, 500)
            });
            asked += 1;
            killed += c.suggest(format!("{w}{end}").as_bytes()).is_none() as u32;
            pause.join().unwrap();
        }
    }
    if killed > 0 {
        println!("{:?}", c.log);
    }
    (asked, killed)
}

#[test]
#[ignore]
fn review_single_capital_letters() {
    for lang in ["sk-repaired", "cs", "de", "hu"] {
        let mut c = pack(lang);
        c.allowed = 1000;
        let died: String = ('A'..='Z').chain("ÁÉÍÓÖŐÚÜŰČŠŽĽ".chars()).filter(|l| c.suggest(l.to_string().as_bytes()).is_none()).collect();
        println!("{lang}: suggestions end the worker for {died:?}; still checks: {:?}; {:?}", states(&mut c, &["a"]), c.log.first());
    }
    let read = |end| std::fs::read(format!("target/packs/hu/a.{end}")).unwrap();
    let mut raw = raw();
    let input = raw.stdin.as_mut().unwrap();
    input.write_all(&request(b'L', &[&read("aff"), &read("dic")])).unwrap();
    input.write_all(&request(b'S', &[b"X"])).unwrap();
    println!("{}", String::from_utf8_lossy(&raw.wait_with_output().unwrap().stderr));
}

// The reviewer is not a native speaker of either language.
const SK_HARD: &str = "najťažšieho najkrajšími vynásobíme zjednodušíme odmocňovanie pravouhlého päťuholník rovnobežník kosoštvorca súčiniteľ trojčlenkou menovateľom čitateľa zátvorkách nerovnicami dvojhlások rozkazovacieho privlastňovacích zvratným vzťažnými podraďovacie priraďovacím príslovkové prísudkom štúrovcov osvietenstva Uhorska Habsburgovcov poddanstvo priemyselnej kolektivizáciou Tatrách Dunajom Považie vrchovinou ľadovcové polostrove rovnobežky poludníkmi mäsožravce bylinožravcov dvojklíčnolistové peľových tkanivách nervovou oxidačné hydroxidom rozpúšťadlo elektrónový urýchľovač";
const CS_HARD: &str = "nejtěžšího nejkrásnějšími vynásobíme zjednodušíme odmocňování pravoúhlého pětiúhelník rovnoběžník kosočtverce součinitel trojčlenkou jmenovatelem čitatele závorkách nerovnicemi dvojhlásek rozkazovacího přivlastňovacích zvratným vztažnými podřadicí souřadicí příslovečné přísudkem obrozenců osvícenství Přemyslovců Habsburků poddanství průmyslové kolektivizací Krkonoších Vltavou Polabí vrchovinou ledovcové poloostrově rovnoběžky poledníky masožravci býložravců dvouděložné pylových tkáních nervovou oxidační hydroxidem rozpouštědlo elektronový urychlovač";
const SK_EVERYDAY: &str = "môjho mojom tvojom svojom našom vašom našou vašou našich vašich našim vašim našimi vašimi našej vašej nášho vášho nášmu vášmu ktorom ktorými tomto týmto akýmkoľvek sebou mnou tebou nimi ňou ňom niečím nikoho čoho dvoch troma piatimi oboch obidvaja trinásty najviac najmenej najskôr najneskôr najlepší najlepšie najväčší najmenší najradšej najhorší dobre lepšie prečo nemôžem chcel by som robíme urobíš spravím zajtrajšia";
const CS_EVERYDAY: &str = "mého mém tvém svém našem vašem našeho vašeho našimi vašimi naší vaší našich vašich kterém kterými tomto tímto jakýmkoli sebou mnou tebou nimi ní něm něčím nikoho čeho dvou třemi pěti obou oba třináctý nejvíc nejvíce nejméně nejdřív nejpozději nejlepší nejlépe největší nejmenší nejradši nejhorší bychom abych kdybys abychom jste jsme vždyť přece nemůžu chtěl uděláš zítřejší";
/// Everyday words typed without their diacritics; none is meant to be a word of its own.
const SK_BARE: &str = "neskor budu podla ludi ludia skolu ziaci moze mozem nemozem ktory ktora ktore uz kazdy tyzden dakujem prosim musim vies hovori pise este tiez velmi vela vecer preco daleko spat pat sest devat dvanast stale ziadny prist spravit ulohu ucitel cvicenie pisomka zosit otazka odpoved priklad vysledok najlepsi";
const CS_BARE: &str = "pozdeji ucitel zaci muze muzu nemuzu ktery ktera ktere uz kazdy tyden dekuji prosim musim vis rika pise jeste take hodne vecer proc zpet pet sest devet dvanact porad zadny prijit udelat ukol uloha cviceni pisemka sesit otazka odpoved priklad vysledek nejvic nejlepsi lide pristi";

#[test]
#[ignore]
fn review_harder_words() {
    for (lang, name, list) in [
        ("sk-repaired", "hard", SK_HARD),
        ("sk", "everyday, as published", SK_EVERYDAY),
        ("sk-repaired", "everyday", SK_EVERYDAY),
        ("cs", "hard", CS_HARD),
        ("cs", "everyday", CS_EVERYDAY),
        ("sk-repaired", "BARE, should be refused", SK_BARE),
        ("cs", "BARE, should be refused", CS_BARE),
    ] {
        let words: Vec<&str> = list.split(' ').collect();
        let found = states(&mut pack(lang), &words);
        let of = |s: u8| words.iter().zip(&found).filter(|f| *f.1 == s).map(|f| *f.0).collect::<Vec<_>>();
        let (wrong, right) = (of(0), of(1));
        println!("{lang}, {name}: {} words, accepted {}, refused {}", words.len(), right.len(), wrong.len());
        println!("   {}", if name.starts_with("BARE") { format!("accepted: {right:?}") } else { format!("refused: {wrong:?}") });
    }
}
