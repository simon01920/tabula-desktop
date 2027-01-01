//! Measurements. Prints plain text; REPORT.md holds the reading of it.
use crate::driver::*;
use crate::worker::{RIGHT, SKIPPED, WRONG};
use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::time::{Duration, Instant};

const LANGUAGES: [(&str, &str); 4] = [("sk", "sk_SK"), ("cs", "cs_CZ"), ("de", "de_DE_frami"), ("hu", "hu_HU")];

// ---- making the packs: UTF-8 from what the sources publish ----

fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

/// Hungarian: the text is UTF-8, but every flag is one raw byte, in the same lines. The bytes above 127 become
/// letters of their own (U+0180 and up: no white space among them) and `FLAG UTF-8` says so.
fn hungarian(aff: &[u8]) -> String {
    let mut out = String::new();
    for line in aff.split(|&b| b == b'\n') {
        let text = std::str::from_utf8(line);
        let mut fields = line.split(|&b| b == b' ');
        let key = fields.next().unwrap_or_default();
        if line.starts_with(b"#") || line.starts_with(b"NAME") {
            continue;
        } else if [&b"AF"[..], b"SFX", b"PFX"].contains(&key) {
            let flags = fields.next().unwrap_or_default();
            let rest = &line[(key.len() + 1 + flags.len()).min(line.len())..];
            out += &latin1(key);
            out.push(' ');
            out.extend(flags.iter().map(|&b| if b < 128 { b as char } else { char::from_u32(0x100 + b as u32).expect("a letter") }));
            out += std::str::from_utf8(rest).expect("only flags are bytes");
        } else {
            out += text.expect("only flags are bytes");
        }
        out.push('\n');
        if line.starts_with(b"SET ") {
            out += "FLAG UTF-8\n";
        }
    }
    out
}

/// Applies a repair file (its format is explained in it) to copies of the two texts. Anything that does not fit is an
/// error, so that a new version of the dictionary cannot be repaired by accident.
fn repair(patch: &str, aff: &str, dic: &str) -> Result<(String, String), String> {
    let mut texts = [aff, dic].map(|t| t.lines().map(|l| vec![l]).collect::<Vec<_>>());
    let mut place = None;
    for line in patch.lines().filter(|l| !l.starts_with('#')) {
        if line.is_empty() {
            place = None;
            continue;
        }
        let (op, text) = line.split_at_checked(6).ok_or(line)?;
        let file = ["aff", "dic"].iter().position(|f| op.starts_with(f)).ok_or(line)?;
        let lines = &mut texts[file];
        match &op[3..] {
            " - " => {
                let mut at = (0..lines.len()).filter(|&i| lines[i] == [text]);
                let (Some(found), None) = (at.next(), at.next()) else { return Err(format!("not there exactly once: {line}")) };
                lines[found].clear();
                place = Some((file, found));
            }
            " + " => match place {
                Some((f, at)) if f == file => lines[at].push(text),
                _ => lines.push(vec![text]),
            },
            _ => return Err(line.into()),
        }
    }
    let [aff, dic] = texts.map(|t| t.concat().join("\n") + "\n");
    Ok((aff, dic))
}

#[test]
fn a_repair_fits_or_fails() {
    let (aff, dic) = ("SET UTF-8\nold\nx", "2\na\nb\nb");
    let done = repair("# why\n\naff - old\naff + new\naff + two\ndic - a\n", aff, dic).unwrap();
    assert_eq!(done, ("SET UTF-8\nnew\ntwo\nx\n".into(), "2\nb\nb\n".into()));
    assert_eq!(repair("dic - a\n\ndic + c", aff, dic).unwrap().1, "2\nb\nb\nc\n");
    for wrong in ["dic - c", "dic - b", "dic a", "xyz + a", "aff * old", "š"] {
        assert!(repair(wrong, aff, dic).is_err(), "{wrong}");
    }
}

pub fn pack_all() {
    for (lang, file) in LANGUAGES {
        let source = format!("dictionaries/{lang}/{file}");
        let (aff, dic) =
            (fs::read(format!("{source}.aff")).expect("run fetch.sh"), fs::read(format!("{source}.dic")).expect("run fetch.sh"));
        let (aff, dic) = match lang {
            "de" => (latin1(&aff).replacen("SET ISO8859-1", "SET UTF-8", 1), latin1(&dic)),
            "hu" => (hungarian(&aff), String::from_utf8(dic).expect("UTF-8")),
            _ => (String::from_utf8(aff).expect("UTF-8"), String::from_utf8(dic).expect("UTF-8")),
        };
        let out = format!("target/packs/{lang}");
        fs::create_dir_all(&out).expect("folder");
        if lang == "sk" {
            let patch = fs::read_to_string("../../tools/dictionaries/repair/sk/repair.txt").expect("the repair");
            let (aff, dic) = repair(&patch, &aff, &dic).expect("the repair fits this version");
            fs::create_dir_all("target/packs/sk-repaired").expect("folder");
            fs::write("target/packs/sk-repaired/a.aff", aff).expect("write");
            fs::write("target/packs/sk-repaired/a.dic", dic).expect("write");
        }
        println!("{lang}: aff {} bytes, dic {} bytes, as UTF-8", aff.len(), dic.len());
        fs::write(format!("{out}/a.aff"), aff).expect("write");
        fs::write(format!("{out}/a.dic"), dic).expect("write");
    }
}

// ---- helpers ----

fn open(lang: &str) -> Checker {
    let (aff, dic) = files(lang);
    let (checker, load) = Checker::new(program(), aff, dic);
    assert!(matches!(load, Load::Ready(_)), "{lang}: {load:?}");
    checker
}
fn files(lang: &str) -> (Vec<u8>, Vec<u8>) {
    let read = |end| fs::read(format!("target/packs/{lang}/a.{end}")).expect("run `pack` first");
    (read("aff"), read("dic"))
}
fn program() -> std::path::PathBuf {
    std::env::current_exe().expect("own path")
}
fn text(lang: &str, what: &str) -> String {
    fs::read_to_string(format!("texts/{}-{what}.txt", &lang[..2])).expect("texts")
}
/// Roughly what `Intl.Segmenter` gives: runs of letters, apostrophe inside; words with digits are left out.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| !w.is_empty() && !w.contains(|c: char| c.is_ascii_digit()))
        .map(String::from)
        .collect()
}
fn bytes(words: &[String]) -> Vec<&[u8]> {
    words.iter().map(|w| w.as_bytes()).collect()
}
fn ms(t: Duration) -> f64 {
    t.as_secs_f64() * 1e3
}
/// 50th, 95th, 99th percentile and the highest.
fn spread(mut v: Vec<f64>) -> String {
    v.sort_by(f64::total_cmp);
    let at = |p: f64| v[((v.len() as f64 * p).ceil() as usize).clamp(1, v.len()) - 1];
    format!("p50 {:.3}  p95 {:.3}  p99 {:.3}  max {:.3}  (n={})", at(0.5), at(0.95), at(0.99), at(1.0), v.len())
}
fn typos(lang: &str) -> Vec<(String, String, String)> {
    let field = |f: Option<&str>| f.expect("class wrong right").to_string();
    text(lang, "typos").lines().map(|l| l.split(' ')).map(|mut f| (field(f.next()), field(f.next()), field(f.next()))).collect()
}
/// One swap of neighbours in the middle of up to 300 different longer words of the note.
fn swapped(lang: &str) -> Vec<(String, String)> {
    let all: BTreeSet<String> = words(&text(lang, "note")).into_iter().filter(|w| w.chars().count() >= 5).collect();
    let step = all.len().div_ceil(300);
    all.into_iter()
        .step_by(step)
        .filter_map(|w| {
            let mut c: Vec<char> = w.chars().collect();
            let i = c.len() / 2;
            c.swap(i, i + 1);
            let bad: String = c.into_iter().collect();
            (bad != w).then_some((bad, w))
        })
        .collect()
}
struct Load_(u64, u64);
fn cpu() -> Load_ {
    #[cfg(windows)]
    let (idle, all) = win::cpu_times();
    #[cfg(not(windows))]
    let (idle, all) = (0, 1);
    Load_(idle, all)
}
impl Load_ {
    fn since(&self) -> String {
        let now = cpu();
        format!("{:.0} %", 100.0 - 100.0 * (now.0 - self.0) as f64 / (now.1 - self.1).max(1) as f64)
    }
}

// ---- correctness ----

pub fn quality(lang: &str) {
    {
        println!("\n## {lang}");
        let mut c = open(lang);
        c.suggest_limit = Duration::from_secs(60);
        let right = words_of_list(&text(lang, "right"));
        let states = c.check(&bytes(&right));
        let refused: Vec<_> = right.iter().zip(&states).filter(|(_, s)| **s != RIGHT).map(|(w, _)| w).collect();
        println!("right words: {}, refused {}: {refused:?}", right.len(), refused.len());

        let note = words(&text(lang, "note"));
        let states = c.check(&bytes(&note));
        let marked: Vec<_> = note.iter().zip(&states).filter(|(_, s)| **s != RIGHT).map(|(w, _)| w.as_str()).collect();
        let different: BTreeSet<_> = marked.iter().collect();
        println!(
            "note: {} words, {} different; marked {} ({} different): {different:?}",
            note.len(),
            note.iter().collect::<HashSet<_>>().len(),
            marked.len(),
            different.len()
        );

        let list = typos(lang);
        let targets: Vec<String> = list.iter().map(|t| t.2.clone()).collect();
        let refused: BTreeSet<_> = targets.iter().zip(c.check(&bytes(&targets))).filter(|(_, s)| *s != RIGHT).map(|(w, _)| w).collect();
        println!("intended words of the typo list refused: {refused:?}");
        let wrong: Vec<String> = list.iter().map(|t| t.1.clone()).collect();
        let states = c.check(&bytes(&wrong));
        let missed: Vec<_> = list.iter().zip(&states).filter(|(_, s)| **s != WRONG).map(|(t, _)| format!("{}>{}", t.1, t.2)).collect();
        println!("typos: {}, not noticed {}: {missed:?}", list.len(), missed.len());
        let noticed: Vec<_> = list.iter().zip(&states).filter(|(_, s)| **s == WRONG).map(|(t, _)| t.clone()).collect();
        for class in ["D", "I", "U", "K", "G", ""] {
            let of: Vec<_> = noticed.iter().filter(|t| t.0.starts_with(class)).map(|t| (t.1.clone(), t.2.clone())).collect();
            if !of.is_empty() {
                ranks(&mut c, if class.is_empty() { "all" } else { class }, &of, class.is_empty());
            }
        }
        c.edits_only = true;
        let list: Vec<_> = noticed.iter().map(|t| (t.1.clone(), t.2.clone())).collect();
        ranks(&mut c, "all, without the search by likeness", &list, false);
        c.edits_only = false;
        let more = swapped(lang);
        let only: Vec<String> = more.iter().map(|m| m.0.clone()).collect();
        let states = c.check(&bytes(&only));
        let fine = bytes(&more.iter().map(|m| m.1.clone()).collect::<Vec<_>>()).iter().map(|w| c.check(&[w])[0]).collect::<Vec<_>>();
        let more: Vec<_> =
            more.into_iter().zip(states.iter().zip(fine)).filter(|(_, s)| (*s.0, s.1) == (WRONG, RIGHT)).map(|m| m.0).collect();
        ranks(&mut c, "generated swaps", &more, false);
        println!("faults: {:?}", c.log);
    }
}
fn words_of_list(text: &str) -> Vec<String> {
    text.split_whitespace().map(String::from).collect()
}

fn ranks(c: &mut Checker, name: &str, list: &[(String, String)], show: bool) {
    let mut at = [0; 4];
    let mut lost = Vec::new();
    for (wrong, right) in list {
        // the quality run waits 60 s, so that a busy computer does not change the result
        let found = c.suggest(wrong.as_bytes()).expect("an answer");
        match found.iter().position(|f| f == right) {
            Some(0) => at[0] += 1,
            Some(1..3) => at[1] += 1,
            Some(3..5) => at[2] += 1,
            place => {
                at[3] += 1;
                lost.push(format!(
                    "{wrong}>{right}@{}:{}",
                    place.map_or("-".into(), |p| (p + 1).to_string()),
                    found[..found.len().min(5)].join(",")
                ));
            }
        }
    }
    let share = |n: usize| 100.0 * n as f64 / list.len() as f64;
    println!(
        "suggestions, {name}: {} typos; first {:.1} %, first three {:.1} %, first five {:.1} %",
        list.len(),
        share(at[0]),
        share(at[0] + at[1]),
        share(at[0] + at[1] + at[2])
    );
    if show {
        println!("  not among five: {lost:#?}");
    }
}

/// By hand: what does it say to these words?
pub fn ask(lang: &str, words: &[&str]) {
    let mut c = open(lang);
    for w in words {
        let start = Instant::now();
        let found = c.suggest(w.as_bytes());
        println!(
            "{w}: {} {found:?} {:.0} ms",
            ["wrong", "right", "skipped", "UNCHECKED"][c.check(&[w.as_bytes()])[0] as usize],
            ms(start.elapsed())
        );
    }
    println!("{:?}", c.log);
}

/// Ordinary words only, for 40 seconds, under the real limits: does a busy computer get a healthy worker killed?
pub fn steady(lang: &str) {
    let mut c = open(lang);
    c.allowed = 1000;
    let note = words(&text(lang, "note"));
    let wrong: Vec<String> = typos(lang).into_iter().map(|t| t.1).collect();
    let (start, before) = (Instant::now(), cpu());
    let (mut rounds, mut asked, mut slowest) = (0, 0, 0.0f64);
    while start.elapsed() < Duration::from_secs(40) {
        c.check(&bytes(&note));
        for w in wrong.iter().skip(rounds % wrong.len()).take(3) {
            let one = Instant::now();
            c.suggest(w.as_bytes());
            slowest = slowest.max(ms(one.elapsed()));
            asked += 1;
        }
        rounds += 1;
    }
    println!(
        "{lang}: {rounds} notes, {asked} suggestions (slowest {slowest:.0} ms), processors busy {}, faults {:#?}",
        before.since(),
        c.log
    );
}

/// Words from standard input, separated by white space: prints the ones it refuses.
pub fn refused(lang: &str) {
    let list = words_of_list(&std::io::read_to_string(std::io::stdin()).expect("words"));
    let states = open(lang).check(&bytes(&list));
    let refused: Vec<_> = list.iter().zip(states).filter(|(_, s)| *s != RIGHT).map(|(w, _)| w.as_str()).collect();
    println!("{lang}: {} words, refused {}: {}", list.len(), refused.len(), refused.join(" "));
}

// ---- speed and memory ----

/// Processor time of the worker so far, in ms: what a request costs when other programs keep the computer busy.
#[cfg(all(windows, target_arch = "x86_64"))]
fn worked(c: &mut Checker) -> f64 {
    static RATE: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    let rate = *RATE.get_or_init(|| {
        let (start, ticks) = (Instant::now(), unsafe { std::arch::x86_64::_rdtsc() });
        std::thread::sleep(Duration::from_millis(300));
        (unsafe { std::arch::x86_64::_rdtsc() } - ticks) as f64 / ms(start.elapsed())
    });
    win::cycles(c.worker().expect("alive")) as f64 / rate
}
#[cfg(not(all(windows, target_arch = "x86_64")))]
fn worked(_: &mut Checker) -> f64 {
    0.0
}

pub fn speed(lang: &str) {
    let idle = cpu();
    std::thread::sleep(Duration::from_secs(1));
    println!("processors busy before the run: {}", idle.since());
    let empty = Worker::start(&program()).expect("worker");
    empty.send(b'L', &[b"", b"0"]);
    std::thread::sleep(Duration::from_millis(200));
    #[cfg(windows)]
    println!("a worker without dictionary: {:?} KiB (resident, peak resident, private, peak private)", empty.memory().map(|b| b >> 10));
    {
        println!("\n## {lang}");
        let all = cpu();
        // loading: process start, files read, text through the pipe, engine ready
        let (mut whole, mut engine) = (Vec::new(), Vec::new());
        for _ in 0..20 {
            let start = Instant::now();
            let (aff, dic) = files(lang);
            let (_checker, load) = Checker::new(program(), aff, dic);
            whole.push(ms(start.elapsed()));
            let Load::Ready(micros) = load else { panic!("{load:?}") };
            engine.push(micros as f64 / 1e3);
        }
        println!("load, all of it, ms: {}", spread(whole));
        println!("load, processor time of the worker, ms: {}", spread((0..5).map(|_| worked(&mut open(lang))).collect()));
        println!("load, engine only, ms: {}", spread(engine));

        let mut c = open(lang);
        #[cfg(windows)]
        println!("memory after loading, KiB: {:?}", c.worker().expect("alive").memory().map(|b| b >> 10));

        let note = words(&text(lang, "note"));
        let many: Vec<String> = note.iter().cycle().take(10_000).cloned().collect();
        for (name, list) in [("note", &note), ("10,000 words", &many)] {
            let list = bytes(list);
            let mut times = Vec::new();
            let before = worked(&mut c);
            for _ in 0..20 {
                let start = Instant::now();
                c.check(&list);
                times.push(ms(start.elapsed()));
            }
            println!("{name}, processor time of the worker, mean, ms: {:.2}", (worked(&mut c) - before) / 20.0);
            let mut sorted = times.clone();
            sorted.sort_by(f64::total_cmp);
            println!(
                "{name} ({} words) with the pipe, ms: {}; {:.0} words per second",
                list.len(),
                spread(times),
                list.len() as f64 / sorted[10] * 1e3
            );
        }
        // one word: engine only, in microseconds; right and wrong words, every different one once
        let wrong: Vec<String> = typos(lang).into_iter().map(|t| t.1).chain(swapped(lang).into_iter().map(|s| s.0)).collect();
        let different: BTreeSet<String> = note.iter().cloned().collect();
        for (name, list) in [("right", different.iter().cloned().collect::<Vec<_>>()), ("wrong", wrong.clone())] {
            let list = bytes(&list);
            let w = c.worker().expect("alive");
            w.send(b'P', &list);
            let nanos = w.reply(Duration::from_secs(60)).expect("times");
            let micros: Vec<f64> = nanos.chunks(4).map(|n| u32::from_le_bytes(n.try_into().expect("4")) as f64 / 1e3).collect();
            println!("one {name} word, engine, microseconds: {}", spread(micros.clone()));
            println!("  10,000 such words, engine: {:.1} ms", micros.iter().sum::<f64>() / micros.len() as f64 * 10.0);
        }
        let single: Vec<f64> = different
            .iter()
            .map(|w| {
                let start = Instant::now();
                c.check(&[w.as_bytes()]);
                start.elapsed().as_secs_f64() * 1e6
            })
            .collect();
        println!("one word, there and back, microseconds: {}", spread(single));

        let states = c.check(&bytes(&wrong));
        let marked: Vec<_> = wrong.iter().zip(states).filter(|(_, s)| *s == WRONG).map(|(w, _)| w).collect();
        c.edits_only = true;
        let mut cost = Vec::new();
        for w in &marked {
            let before = worked(&mut c);
            if c.suggest(w.as_bytes()).is_some() {
                cost.push(worked(&mut c) - before);
            }
        }
        println!("suggestions without the search by likeness, processor time, ms: {}", spread(cost));
        c.edits_only = false;
        let (mut slow, mut cost) = (Vec::new(), Vec::new());
        for w in marked {
            let (start, before) = (Instant::now(), worked(&mut c));
            if c.suggest(w.as_bytes()).is_some() {
                cost.push(worked(&mut c) - before);
            }
            slow.push((ms(start.elapsed()), w));
        }
        println!("suggestions, ms: {}", spread(slow.iter().map(|s| s.0).collect()));
        println!("  processor time of the same, ms: {}", spread(cost));
        slow.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("  slowest: {:?}", slow[..5].iter().map(|(t, w)| format!("{w} {t:.0}")).collect::<Vec<_>>());
        let hand: HashSet<String> = typos(lang).into_iter().map(|t| t.1).collect();
        println!("  hand-written typos only: {}", spread(slow.iter().filter(|s| hand.contains(s.1)).map(|s| s.0).collect()));
        #[cfg(windows)]
        println!("memory after all that, KiB: {:?}", c.worker().expect("alive").memory().map(|b| b >> 10));
        println!("faults: {:?}; processors busy: {}", c.log, all.since());
    }
}

// ---- hostile input ----

struct Random(u64);
impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

fn short(bytes: &[u8]) -> String {
    let s: String = String::from_utf8_lossy(bytes).escape_debug().collect();
    if s.chars().count() > 44 { format!("{}... ({} bytes)", s.chars().take(30).collect::<String>(), bytes.len()) } else { s }
}

pub fn hostile() {
    for lang in ["sk-repaired", "cs", "de", "hu"] {
        println!("\n## {lang}: words, with the cap of 40 letters");
        let mut c = open(lang);
        c.allowed = 1000;
        let right = words_of_list(&text(lang, "right"));
        let piece = |n: usize| right.iter().flat_map(|w| w.chars()).take(n).collect::<String>();
        let list: Vec<Vec<u8>> = vec![
            vec![b'a'; 10_000],
            "š".repeat(10_000).into(),
            "a".repeat(40).into(),
            "á".repeat(40).into(),
            "a-".repeat(20).into(),
            "-".repeat(40).into(),
            ".".repeat(40).into(),
            "bábalak".repeat(5).into(),
            ("bábalakk".repeat(4) + "bábalaq").into(),
            piece(40).into(),
            (right[0].repeat(8).chars().take(39).collect::<String>() + "q").into(),
            "Ą".repeat(40).into(),
            "🔭".repeat(40).into(),
            "\u{301}".repeat(40).into(),
            "s\u{30c}kola".into(),
            "\u{202e}alokš\u{200b}".into(),
            "ŠKOLA-škola-ŠkOlA-'-".into(),
            b"\xff\xfe\xfd".to_vec(),
            b"\xc5".to_vec(),
            b"ab\0cd".to_vec(),
            b"\x1b[2J\x07\r\n".to_vec(),
            b"".to_vec(),
            "123456789012345678901234567890,.-1".into(),
            "İıſßẞǅ".into(),
        ];
        for w in &list {
            let start = Instant::now();
            let state = c.check(&[w])[0];
            let checked = ms(start.elapsed());
            let start = Instant::now();
            let found = if state == SKIPPED { Some(vec![]) } else { c.suggest(w) };
            let suggested = ms(start.elapsed());
            let name = ["wrong", "right", "skipped", "UNCHECKED"][state as usize];
            println!(
                "{}: {name}, {checked:.1} ms; suggestions {} in {suggested:.0} ms",
                short(w),
                found.map_or("NONE, LIMIT".into(), |f| f.len().to_string())
            );
        }
        println!("faults: {:#?}", c.log);
        let alive = c.check(&[right[0].as_bytes()]);
        println!("still checks afterwards: {}", alive == [RIGHT]);
        // the same kind of word without the cap, to see what the cap is worth
        for w in ["bábalak".repeat(8) + "kbábalakbábalakkbábalakbábalaq", right[0].repeat(12) + "q", "a".repeat(100) + "q"] {
            let w = w.as_bytes();
            let mut c = open(lang);
            let worker = c.worker().expect("alive");
            worker.send(b'P', &[w]);
            let start = Instant::now();
            let outcome = worker.reply(Duration::from_secs(5)).map(|_| ());
            println!("no cap, {}: {outcome:?} after {:.0} ms", short(w), ms(start.elapsed()));
        }
    }
    println!("\n## damaged dictionaries (copies of the Slovak and Hungarian ones)");
    for lang in ["sk", "hu"] {
        let (aff, dic) = files(lang);
        let add = |rules: &str| [&aff[..], b"\n", rules.as_bytes()].concat();
        let cases: Vec<(&str, Vec<u8>, Vec<u8>)> = vec![
            ("one-letter compounds of everything", add("COMPOUNDMIN 1\nCOMPOUNDFLAG z\nSIMPLIFIEDTRIPLE\n"), dic.clone()),
            ("ICONV that makes dashes", add("ICONV 1\nICONV a -a\n"), dic.clone()),
            ("IGNORE vowels", add("IGNORE aeiouyáéíóúý\n"), dic.clone()),
            ("a table of 4 thousand million rules", add("SFX Z Y 4294967295\nSFX Z 0 x .\n"), dic.clone()),
            ("a table of 10^30 rules", add("SFX Z Y 1000000000000000000000000000000\n"), dic.clone()),
            ("MAP with everything alike", add("MAP 1\nMAP aáäbcčdďeéfghiíjklĺľmnňoóôpqrŕsštťuúvwxyýzž\n"), dic.clone()),
            ("rules cut in the middle", aff[..aff.len() / 2 + 1].to_vec(), dic.clone()),
            ("rules empty", vec![], dic.clone()),
            ("words empty", aff.clone(), vec![]),
            ("4 thousand million words announced", aff.clone(), [b"4294967295\n", &dic[..]].concat()),
            ("one word of 1 MiB", aff.clone(), [b"1\n", &vec![b'a'; 1 << 20][..]].concat()),
            (
                "40 MiB of words",
                aff.clone(),
                [b"9\n".to_vec(), (0..4_000_000).flat_map(|n| format!("w{n:08}\n").into_bytes()).collect()].concat(),
            ),
        ];
        for (name, aff, dic) in cases {
            println!("{lang}, {name}: {}", try_dictionary(aff, dic));
        }
        let (mut random, mut outcomes) = (Random(7), std::collections::BTreeMap::<String, u32>::new());
        for _ in 0..60 {
            let mut bad = aff.clone();
            for _ in 0..2 {
                let (from, to) = (random.below(bad.len() - 64), random.below(bad.len() - 64));
                match random.below(3) {
                    0 => bad[to] = b" \n/0.-[]^YN"[random.below(11)],
                    1 => bad.copy_within(from..from + 40, to),
                    _ => bad[to] = bad[from],
                }
            }
            // as text again: the worker refuses anything else at once
            let bad = String::from_utf8_lossy(&bad).into_owned().into_bytes();
            let outcome = try_dictionary(bad, dic.clone());
            *outcomes.entry(outcome.split(" | ").next().expect("one").into()).or_default() += 1;
        }
        println!("{lang}, 60 copies with 2 random damages each: {outcomes:#?}");
    }
}

fn try_dictionary(aff: Vec<u8>, dic: Vec<u8>) -> String {
    let start = Instant::now();
    let (mut c, load) = Checker::new(program(), aff, dic);
    let loaded = ms(start.elapsed());
    c.allowed = 100;
    match load {
        Load::Damaged(why) => format!("refused | {why} ({loaded:.0} ms)"),
        Load::Ready(_) => {
            let list = ["škola", "skola", "aab", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaq", "iskolaudvar", "É", "xay"];
            let states = c.check(&list.map(str::as_bytes));
            let found = list.map(|w| c.suggest(w.as_bytes()).is_some());
            let kinds: BTreeSet<_> = c.log.iter().map(|l| if l.starts_with("Late") { "time limit" } else { "crash" }).collect();
            format!("loads; faults {kinds:?} | {loaded:.0} ms, states {states:?}, suggestions {found:?}, {:?}", c.log)
        }
    }
}

/// Looks for words of at most 40 letters that are slow: real stems of one to eight letters in a row, some with a wrong end.
pub fn search(lang: &str) {
    let (_, dic) = files(lang);
    let dic = String::from_utf8(dic).expect("UTF-8");
    let stems: Vec<&str> = dic
        .lines()
        .skip(1)
        .filter_map(|l| l.split(['/', '\t', ' ']).next())
        .filter(|w| (1..=8).contains(&w.chars().count()) && w.chars().all(char::is_lowercase))
        .collect();
    let mut c = open(lang);
    c.allowed = 1000;
    let mut random = Random(11);
    let mut times = Vec::new();
    for n in 0..20_000 {
        // few different stems give many ways to cut a word
        let few = [0; 3].map(|_| stems[random.below(stems.len())]);
        let mut w = String::new();
        while w.chars().count() < 39 {
            w += few[random.below(1 + n % 3)];
        }
        let mut w: String = w.chars().take(39).collect();
        w.push(if n % 2 == 0 { 'q' } else { 'a' });
        let start = Instant::now();
        let state = c.check(&[w.as_bytes()])[0];
        times.push((ms(start.elapsed()), state, w));
        if c.log.len() > 20 {
            break;
        }
    }
    times.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("{lang}: 40 letters made of stems, one check, ms: {}", spread(times.iter().map(|t| t.0).collect()));
    println!("  over the limit: {} of {}; slowest: {:?}", times.iter().filter(|t| t.1 == UNCHECKED).count(), times.len(), &times[..3]);
    c.log.clear();
    let mut slow = Vec::new();
    let step = (times.len() / 40).max(1);
    let mut faults = 0;
    for (_, _, w) in times.iter().filter(|t| t.1 != UNCHECKED).step_by(step) {
        let start = Instant::now();
        faults += c.suggest(w.as_bytes()).is_none() as u32;
        slow.push(ms(start.elapsed()));
    }
    println!("  suggestions for some of them, ms: {}; over the limit {faults}", spread(slow));
}
