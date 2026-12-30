//! Reads `texts/<lang>.txt` (one sentence per line, numbers written out), writes one WAV per voice, prints measurements.
//! usage: speech-spike <models dir> <eSpeak data dir> <texts dir> <output dir> <runs> <voice>...
#[cfg(feature = "piper")]
mod piper;
#[cfg(feature = "supertonic")]
mod supertonic;
mod wav;

use std::sync::{Arc, atomic::AtomicBool, atomic::Ordering};
use std::time::{Duration, Instant};
use std::{env, fs, path::Path, process::ExitCode, thread};

/// The interface of READ_ALOUD §5.2. Loading is the constructor, releasing is the drop.
pub trait Voice {
    /// The sound of one sentence; ends early (as early as the engine allows) once `stop` is true.
    fn speak(&mut self, text: &str, stop: &Arc<AtomicBool>) -> Result<Vec<f32>, String>;
    /// Known after the first sentence.
    fn sample_rate(&self) -> u32;
    fn phoneme_ids(&self) -> &[i32] {
        &[]
    }
}

/// (name, language, Supertonic speaker or none for Piper)
const VOICES: [(&str, &str, Option<i32>); 9] = [
    ("sk_SK-lili-medium", "sk", None),
    ("cs_CZ-jirka-medium", "cs", None),
    ("en_GB-cori-high", "en", None),
    ("supertonic-sk-F1", "sk", Some(0)),
    ("supertonic-sk-M1", "sk", Some(5)),
    ("supertonic-cs-F1", "cs", Some(0)),
    ("supertonic-cs-M1", "cs", Some(5)),
    ("supertonic-en-F1", "en", Some(0)),
    ("supertonic-en-M1", "en", Some(5)),
];

#[allow(unused_variables)] // with one engine switched off
fn load(
    name: &str,
    lang: &str,
    sid: Option<i32>,
    models: &Path,
    espeak: &Path,
) -> Result<Box<dyn Voice>, String> {
    match sid {
        #[cfg(feature = "piper")]
        None => Ok(Box::new(piper::Piper::load(
            &models.join(name).join(format!("{name}.onnx")),
            espeak,
        )?)),
        #[cfg(feature = "supertonic")]
        Some(sid) => {
            let threads = env::var("SPEECH_THREADS")
                .ok()
                .and_then(|n| n.parse().ok())
                .unwrap_or(2);
            Ok(Box::new(supertonic::Supertonic::load(
                &models.join("supertonic-3-int8"),
                sid,
                lang,
                threads,
            )?))
        }
        #[allow(unreachable_patterns)]
        _ => Err("this build does not contain the engine".into()),
    }
}

/// (memory now, peak) of this process in MB. Now = private bytes on Windows, resident size on macOS.
#[cfg(windows)]
fn memory() -> (f64, f64) {
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        size: u32,
        faults: u32,
        peak_working_set: usize,
        rest: [usize; 7],
        private: usize,
    }
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn K32GetProcessMemoryInfo(process: isize, counters: *mut Counters, size: u32) -> i32;
    }
    let mut c = Counters {
        size: size_of::<Counters>() as u32,
        ..Default::default()
    };
    // SAFETY: Counters has the layout of PROCESS_MEMORY_COUNTERS_EX and states its own size
    unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.size) };
    (c.private as f64 / 1e6, c.peak_working_set as f64 / 1e6)
}

#[cfg(target_os = "macos")]
fn memory() -> (f64, f64) {
    let out = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output();
    let now = out
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok()?.trim().parse::<f64>().ok())
        .unwrap_or(f64::NAN);
    // SAFETY: rusage is plain data, filled by the call
    let peak = unsafe {
        let mut usage: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_SELF, &mut usage);
        usage.ru_maxrss
    };
    (now * 1024.0 / 1e6, peak as f64 / 1e6)
}

fn median(values: &[f64]) -> f64 {
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn measure(
    name: &str,
    models: &Path,
    espeak: &Path,
    texts: &Path,
    out: &Path,
    runs: usize,
) -> Result<bool, String> {
    let &(_, lang, sid) = VOICES.iter().find(|v| v.0 == name).ok_or("unknown voice")?;
    let text = fs::read_to_string(texts.join(format!("{lang}.txt"))).map_err(|e| e.to_string())?;
    if let Some(c) = text.chars().find(|c| c.is_numeric()) {
        return Err(format!("an engine never receives a digit, found {c:?}"));
    }
    let sentences: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let go = Arc::new(AtomicBool::new(false));

    let before = memory().0;
    let start = Instant::now();
    let mut voice = load(name, lang, sid, models, espeak)?;
    let load_s = start.elapsed().as_secs_f64();

    let (mut work, mut wait_s) = (vec![vec![]; sentences.len()], vec![]);
    let (mut first_sound_s, mut slack) = (0.0, f64::INFINITY);
    let (mut pcm, mut ids) = (Vec::new(), String::new());
    for run in 0..runs {
        // Playback starts with the first sentence; is every later one ready when the one before it ends?
        let (mut clock, mut played_until) = (0.0, None);
        for (i, sentence) in sentences.iter().enumerate() {
            let t = Instant::now();
            let sound = voice.speak(sentence, &go)?;
            let took = t.elapsed().as_secs_f64();
            if sound.is_empty() {
                return Err(format!("no sound for sentence {}", i + 1));
            }
            let length = sound.len() as f64 / voice.sample_rate() as f64;
            work[i].push(took / length);
            clock += took;
            if i == 0 {
                wait_s.push(took);
                if run == 0 {
                    first_sound_s = start.elapsed().as_secs_f64();
                }
            }
            slack = played_until.map_or(slack, |end: f64| slack.min(end - clock));
            played_until = Some(played_until.unwrap_or(clock).max(clock) + length);
            if run == 0 {
                pcm.extend_from_slice(&sound);
                pcm.extend(std::iter::repeat_n(0.0, voice.sample_rate() as usize / 5));
                ids += &format!("{:?}\n", voice.phoneme_ids());
            }
        }
    }

    // Stop: how long after the request does the engine come back from the longest sentence?
    let longest = sentences.iter().max_by_key(|s| s.len()).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let (flag, delay) = (stop.clone(), Duration::from_millis(50));
    let timer = thread::spawn(move || {
        thread::sleep(delay);
        flag.store(true, Ordering::Relaxed);
    });
    let t = Instant::now();
    voice.speak(longest, &stop)?;
    let stop_ms = (t.elapsed().as_secs_f64() - delay.as_secs_f64()).max(0.0) * 1e3;
    timer.join().unwrap();

    let (rate, loaded) = (voice.sample_rate(), memory().0);
    drop(voice);
    let (after, peak) = memory();

    wav::write(&out.join(format!("{name}.wav")), &pcm, rate).map_err(|e| e.to_string())?;
    if ids.contains(char::is_numeric) {
        fs::write(out.join(format!("{name}.ids.txt")), ids).map_err(|e| e.to_string())?;
    }
    let per_sentence: Vec<f64> = work.iter().map(|w| median(w)).collect();
    let all: Vec<f64> = work.concat();
    println!(
        "SPEED  | {name:<18} | load {load_s:5.2} s | first sound, cold {first_sound_s:5.2} s, warm {:5.2} s | work per second of speech: median {:.2}, slowest sentence {:.2}, worst single {:.2} | gap-free by {slack:5.2} s | stop {stop_ms:4.0} ms",
        median(&wait_s),
        median(&all),
        per_sentence.iter().copied().fold(0.0, f64::max),
        all.iter().copied().fold(0.0, f64::max),
    );
    println!(
        "MEMORY | {name:<18} | before {before:4.0} MB | loaded {loaded:4.0} MB | after release {after:4.0} MB | peak of the process {peak:4.0} MB"
    );
    let check = wav::check(&pcm, rate, text.chars().count());
    println!("SOUND  | {name:<18} | {check}");
    Ok(check.ok())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let [models, espeak, texts, out, runs, voices @ ..] = &args[..] else {
        eprintln!("usage: speech-spike <models> <espeak data> <texts> <output> <runs> <voice>...");
        return ExitCode::from(2);
    };
    let runs = runs
        .parse()
        .ok()
        .filter(|&n| n > 0)
        .expect("runs must be a positive number");
    fs::create_dir_all(out).expect("output folder");
    let mut good = true;
    for name in voices {
        match measure(
            name,
            Path::new(models),
            Path::new(espeak),
            Path::new(texts),
            Path::new(out),
            runs,
        ) {
            Ok(ok) => good &= ok,
            Err(e) => {
                println!("FAILED | {name:<18} | {e}");
                good = false;
            }
        }
    }
    if good {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
