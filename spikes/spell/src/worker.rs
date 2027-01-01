//! The worker: reads length-prefixed requests from standard input and answers on standard output. It opens no file.
use std::io::{Read, Write, stdin, stdout};
use std::time::Instant;

pub const MAX_FRAME: usize = 48 << 20;
/// EDITOR.md §2.2: a word over 40 letters is not checked.
pub const MAX_LETTERS: usize = 40;

pub const WRONG: u8 = 0;
pub const RIGHT: u8 = 1;
pub const SKIPPED: u8 = 2;

fn reply(payload: &[u8]) {
    let mut out = stdout().lock();
    let done = out.write_all(&(payload.len() as u32).to_le_bytes()).and_then(|()| out.write_all(payload)).and_then(|()| out.flush());
    if done.is_err() {
        std::process::exit(0); // the app is gone
    }
}

/// Splits `count` strings, each with a length of 32 bits in front. `None`: the frame is damaged.
fn parts(mut rest: &[u8]) -> Option<Vec<&[u8]>> {
    let mut all = Vec::new();
    while !rest.is_empty() {
        let (len, tail) = rest.split_first_chunk::<4>()?;
        let (part, tail) = tail.split_at_checked(u32::from_le_bytes(*len) as usize)?;
        all.push(part);
        rest = tail;
    }
    Some(all)
}

fn word(bytes: &[u8]) -> Option<&str> {
    let word = std::str::from_utf8(bytes).ok()?;
    let letters = word.chars().count();
    (letters > 0 && letters <= MAX_LETTERS && !word.contains(char::is_control)).then_some(word)
}

#[allow(unconditional_recursion)]
fn overflow(n: u64) -> u64 {
    std::hint::black_box(overflow(std::hint::black_box(n + 1)) + n)
}

pub fn run() {
    // a crash must not open a system error dialog
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Diagnostics::Debug::{SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SetErrorMode};
        SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
    }
    let mut dict: Option<spellbook::Dictionary> = None;
    let mut input = stdin().lock();
    loop {
        let mut len = [0; 4];
        // input closed: the app has ended, so do we
        if input.read_exact(&mut len).is_err() {
            return;
        }
        let len = u32::from_le_bytes(len) as usize;
        if len == 0 || len > MAX_FRAME {
            return;
        }
        let mut frame = vec![0; len];
        if input.read_exact(&mut frame).is_err() {
            return;
        }
        let Some(args) = parts(&frame[1..]) else { return };
        match (frame[0], &dict) {
            (b'L', _) => {
                let [aff, dic] = args[..] else { return };
                let (Ok(aff), Ok(dic)) = (std::str::from_utf8(aff), std::str::from_utf8(dic)) else {
                    reply(b"Enot UTF-8");
                    continue;
                };
                let start = Instant::now();
                match spellbook::Dictionary::new(aff, dic) {
                    Ok(new) => {
                        dict = Some(new);
                        let micros = start.elapsed().as_micros() as u32;
                        reply(&[b"R", &micros.to_le_bytes()[..]].concat());
                    }
                    Err(why) => reply(format!("E{why}").as_bytes()),
                }
            }
            // one byte per word, sent at once: if a word hangs or kills us, the driver knows which one it was
            (b'C', Some(dict)) => {
                let mut out = stdout().lock();
                let _ = out.write_all(&(args.len() as u32).to_le_bytes());
                for bytes in args {
                    let state = word(bytes).map_or(SKIPPED, |w| dict.check(w) as u8);
                    if out.write_all(&[state]).and_then(|()| out.flush()).is_err() {
                        return;
                    }
                }
            }
            (b'S' | b'E', Some(dict)) => {
                let mut found = Vec::new();
                if let Some(w) = args.first().and_then(|b| word(b)) {
                    dict.suggester().with_ngram_suggestions(frame[0] == b'S').suggest(w, &mut found);
                }
                reply(found.join("\n").as_bytes());
            }
            // measuring only: nanoseconds per check, without the pipe; the cap does not apply
            (b'P', Some(dict)) => {
                let mut times = Vec::with_capacity(args.len() * 4);
                for w in args.iter().filter_map(|b| std::str::from_utf8(b).ok()) {
                    let start = Instant::now();
                    std::hint::black_box(dict.check(std::hint::black_box(w)));
                    times.extend((start.elapsed().as_nanos().min(u32::MAX as u128) as u32).to_le_bytes());
                }
                reply(&times);
            }
            // tests only: hang, overflow the stack, eat memory, panic
            (b'H', _) => loop {
                std::hint::spin_loop();
            },
            (b'O', _) => reply(&overflow(0).to_le_bytes()),
            (b'M', _) => {
                let mut hoard = Vec::new();
                loop {
                    hoard.push(std::hint::black_box(vec![1u8; 1 << 20]));
                }
            }
            (b'X', _) => panic!("test"),
            _ => return,
        }
    }
}
