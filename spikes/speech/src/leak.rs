//! Leak test: load, speak one sentence, release; again and again, with the memory after each release.
//! A real leak grows with the rounds; pages kept by the allocator level off.
use crate::{VOICES, load, median, memory};
use std::sync::{Arc, atomic::AtomicBool};
use std::{fs, path::Path, process::Command, thread, time::Duration, time::Instant};

/// MB per round, least squares.
fn slope(y: &[f64]) -> f64 {
    let n = y.len() as f64;
    let (mx, my) = ((n - 1.0) / 2.0, y.iter().sum::<f64>() / n);
    let (mut xy, mut xx) = (0.0, 0.0);
    for (i, v) in y.iter().enumerate() {
        xy += (i as f64 - mx) * (v - my);
        xx += (i as f64 - mx).powi(2);
    }
    xy / xx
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
    for round in 0..rounds {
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
        if relief {
            let t = Instant::now();
            returned.push(memory::relieve());
            relief_ms.push(t.elapsed().as_secs_f64() * 1e3);
        }
        let now = memory::now();
        in_use.push(now.in_use);
        held.push(now.held);
        resident.push(now.resident);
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
    // One full turn of all voices is the first round of a comparison.
    let turn = voices.len();
    let growth = held[rounds - 1] - held[turn - 1];
    let late = slope(&in_use[rounds / 3..]);
    let (leak, high) = (late > 0.05, growth > 10.0);
    println!(
        "LEAK   | {label} | {}, {} | in use: start {:.1}, first {:.1}, last {:.1} MB, {late:.3} MB per round | held: start {:.0}, first {:.0}, last {:.0}, highest {:.0} MB | resident: first {:.0}, last {:.0} MB | one second later: in use {:.1}, held {:.0}, resident {:.0} MB | loaded, median {:.0} MB | peak {:.0} MB | work {:.2}",
        if leak { "LEAKS" } else { "no leak" },
        if high { "MEMORY KEPT" } else { "memory given back" },
        start.in_use,
        in_use[turn - 1],
        in_use[rounds - 1],
        start.held,
        held[turn - 1],
        held[rounds - 1],
        held.iter().copied().fold(0.0, f64::max),
        resident[turn - 1],
        resident[rounds - 1],
        settled.in_use,
        settled.held,
        settled.resident,
        median(&loaded),
        settled.peak,
        median(&work),
    );
    if std::env::var_os("SPEECH_INSPECT").is_some() {
        for tool in [&["vmmap", "-summary"][..], &["leaks"][..]] {
            println!("INSPECT| {label} | {}", tool.join(" "));
            let out = Command::new(tool[0]).args(&tool[1..]).arg(std::process::id().to_string()).output().map_err(|e| e.to_string())?;
            println!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        }
    }
    Ok(!leak && !high)
}

#[test]
fn slope_of_a_line_and_of_a_level() {
    assert!((slope(&[1.0, 3.0, 5.0, 7.0]) - 2.0).abs() < 1e-9);
    assert!(slope(&[4.0; 9]).abs() < 1e-9);
}
