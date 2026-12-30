//! Leak test: load, speak one sentence, release; again and again, with the memory after each release.
//! A real leak grows with the rounds; pages kept by the allocator level off.
use crate::{VOICES, load, median, memory};
use std::sync::{Arc, atomic::AtomicBool};
use std::{fs, path::Path, process::Command, thread, time::Duration, time::Instant};

/// The program leaks when what it has allocated still grows after the first third of the rounds.
/// 0.001 MB = 1 KB per round. Buffers of 20 to 35 KB that come and go hide leaks near this limit: leaks of 4 KB are
/// found for certain, the 1.3 KB of eSpeak NG were not. `symbols` finds those.
const MAX_SLOPE: f64 = 0.001;
/// Bounds after a release, all rounds: what is allocated, and what the process holds.
const MAX_ALLOCATED: f64 = 20.0;
const MAX_HELD: f64 = 40.0;
/// Written and never freed in each round of the control test (SPEECH_LEAK): well above the limit, because single buffers of 20 to 30 KB come and go.
const CONTROL_LEAK: usize = 4_000;

/// (round, MB allocated) at a third, two thirds and the end -> MB per round over the last two thirds, and the verdict.
/// A leak grows in both halves of that stretch; a buffer that is made once grows in one.
fn verdict(points: &[(usize, f64)]) -> (f64, bool) {
    let slope = |from: usize, to: usize| (points[to].1 - points[from].1) / (points[to].0 - points[from].0) as f64;
    let (all, halves) = (slope(0, 2), slope(0, 1).min(slope(1, 2)));
    (all, (all > MAX_SLOPE && halves > MAX_SLOPE / 2.0) || points[2].1 > MAX_ALLOCATED)
}

/// Bytes per sentence in the symbol test, and what its control leaks.
#[cfg(feature = "piper")]
const MAX_PER_SENTENCE: f64 = 100.0;
#[cfg(feature = "piper")]
const CONTROL_PER_SENTENCE: usize = 1_000;

/// Load once, then only text to sound symbols: `block` sentences to warm up, then two measured blocks.
/// Thousands of sentences take seconds, so a small leak per sentence stands far above the buffers.
#[cfg(feature = "piper")]
pub fn symbols(name: &str, models: &Path, espeak: &Path, texts: &Path, block: usize) -> Result<bool, String> {
    let &(_, lang, _) = VOICES.iter().find(|v| v.0 == name && v.2.is_none()).ok_or("not a Piper voice")?;
    let text = fs::read_to_string(texts.join(format!("{lang}.txt"))).map_err(|e| e.to_string())?;
    let sentences: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let mut voice = crate::piper::Piper::load(&models.join(name).join(format!("{name}.onnx")), espeak)?;
    let control = std::env::var_os("SPEECH_LEAK").is_some();
    let (mut mb, time) = (vec![], Instant::now());
    for _ in 0..3 {
        for i in 0..block {
            voice.symbols(sentences[i % sentences.len()])?;
            if control {
                std::mem::forget(std::hint::black_box(vec![i as u8 | 1; CONTROL_PER_SENTENCE]));
            }
        }
        mb.push(memory::allocated()?.0);
    }
    let per = |from: usize, to: usize| (mb[to] - mb[from]) * 1e6 / ((to - from) * block) as f64;
    let leak = per(0, 2) > MAX_PER_SENTENCE;
    println!(
        "SYMBOL | {name}{} | {} | {:.1} bytes per sentence ({:.1}, then {:.1}) | allocated MB after {block}, {}, {} sentences: {:.3}, {:.3}, {:.3} | {:.1} s",
        if control { ", LEAKING ON PURPOSE" } else { "" },
        if leak { "LEAKS" } else { "no leak" },
        per(0, 2),
        per(0, 1),
        per(1, 2),
        2 * block,
        3 * block,
        mb[0],
        mb[1],
        mb[2],
        time.elapsed().as_secs_f64(),
    );
    Ok(!leak)
}

fn series(values: &[f64]) -> String {
    values.iter().map(|v| format!("{v:.0}")).collect::<Vec<_>>().join(" ")
}

/// Speaks `rounds` times. Several voices take turns, as when a student changes the language.
/// `relief`: ask the allocator for the freed pages after each release.
pub fn run(
    label: &str,
    voices: &[String],
    models: &Path,
    espeak: &Path,
    texts: &Path,
    rounds: usize,
    relief: bool,
) -> Result<bool, String> {
    let go = Arc::new(AtomicBool::new(false));
    let start = memory::now();
    let (mut in_use, mut relief_ms) = (vec![], vec![]);
    let (mut held, mut resident, mut loaded, mut work, mut returned) = (vec![], vec![], vec![], vec![], vec![]);
    // the same voice of the turn was the last one at every point
    let turn = voices.len();
    let third = (rounds / 3).next_multiple_of(turn);
    let end = rounds.next_multiple_of(turn);
    let mut points = vec![];
    let mut finder = String::new();
    for round in 0..end {
        let name = &voices[round % voices.len()];
        let &(_, lang, sid) = VOICES.iter().find(|v| v.0 == name).ok_or("unknown voice")?;
        let text = fs::read_to_string(texts.join(format!("{lang}.txt"))).map_err(|e| e.to_string())?;
        let mut voice = load(name, lang, sid, models, espeak)?;
        let t = Instant::now();
        let sound = voice.speak(text.lines().next().ok_or("no text")?, &go)?;
        work.push(t.elapsed().as_secs_f64() * voice.sample_rate() as f64 / sound.len() as f64);
        drop(sound);
        loaded.push(memory::now().held);
        drop(voice);
        if std::env::var_os("SPEECH_LEAK").is_some() {
            // black_box: otherwise the compiler removes an allocation that nobody reads
            std::mem::forget(std::hint::black_box(vec![round as u8 | 1; CONTROL_LEAK]));
        }
        if relief {
            let t = Instant::now();
            returned.push(memory::relieve());
            relief_ms.push(t.elapsed().as_secs_f64() * 1e3);
        }
        let now = memory::now();
        in_use.push(now.in_use);
        held.push(now.held);
        resident.push(now.resident);
        if [third, 2 * third, end].contains(&(round + 1)) {
            let (mb, says) = memory::allocated()?;
            points.push((round + 1, mb));
            finder = says;
        }
    }
    println!("ROUNDS | {label} | in use MB   | {}", in_use.iter().map(|v| format!("{v:.2}")).collect::<Vec<_>>().join(" "));
    println!("ROUNDS | {label} | held MB     | {}", series(&held));
    println!("ROUNDS | {label} | resident MB | {}", series(&resident));
    if relief {
        println!("ROUNDS | {label} | relief says it returned MB (macOS only) | {}", series(&returned));
        println!("ROUNDS | {label} | relief took, median {:.1} ms", median(&relief_ms));
    }
    // Threads of the engine may need a moment to end.
    thread::sleep(Duration::from_secs(1));
    if relief {
        memory::relieve();
    }
    let settled = memory::now();
    let (slope, leak) = verdict(&points);
    let highest = held.iter().copied().fold(0.0, f64::max);
    let kept = highest > MAX_HELD;
    let show: Vec<_> = points.iter().map(|(round, mb)| format!("round {round}: {mb:.3}")).collect();
    println!(
        "LEAK   | {label} | {}, {} | allocated MB: {}, {slope:.5} per round | {finder} | held MB: start {:.0}, first turn {:.0}, last {:.0}, highest {highest:.0}, one second later {:.0} | resident MB: first turn {:.0}, last {:.0} | loaded {:.0} MB | peak {:.0} MB | work {:.2}",
        if leak { "LEAKS" } else { "no leak" },
        if kept { "MEMORY KEPT" } else { "memory given back" },
        show.join(", "),
        start.held,
        held[turn - 1],
        held[end - 1],
        settled.held,
        resident[turn - 1],
        resident[end - 1],
        median(&loaded),
        settled.peak,
        median(&work),
    );
    if std::env::var_os("SPEECH_INSPECT").is_some() {
        let id = std::process::id().to_string();
        for tool in [["vmmap", "-summary", &id], ["malloc_history", &id, "-allByCount"]] {
            let out = Command::new(tool[0]).args(&tool[1..]).output().map_err(|e| e.to_string())?;
            println!("INSPECT| {label} | {}", tool[0]);
            println!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        }
    }
    Ok(!leak && !kept)
}

#[test]
fn verdict_finds_a_leak_and_only_a_leak() {
    assert!(!verdict(&[(20, 8.74), (40, 8.76), (60, 8.76)]).1); // measured with the fix
    assert!(verdict(&[(20, 8.79), (40, 8.83), (60, 8.86)]).1); // measured before it
    assert!(verdict(&[(20, 5.5), (40, 5.9), (60, 6.3)]).1);
    assert!(!verdict(&[(20, 8.70), (40, 8.80), (60, 8.80)]).1); // one buffer
    assert!(verdict(&[(20, 25.0), (40, 25.0), (60, 25.0)]).1);
}
