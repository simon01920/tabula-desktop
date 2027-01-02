// SPDX-License-Identifier: AGPL-3.0-only
//! The helper is this test program itself, started again for one "test" that does as it is told.

use std::time::{Duration, Instant};

use tabula_helper::{Fault, Helper, Limit, Program, child, frame, parts};

const MEMORY: usize = 64 << 20;
const SOON: Limit = Limit {
    work: Duration::from_secs(5),
    clock: Duration::from_secs(20),
};

#[test]
fn the_helper_itself() {
    if !std::env::args().any(|word| word == "--exact") {
        return;
    }
    child::begin();
    while let Some(request) = child::read(1 << 20) {
        match request[0] {
            b'e' => child::reply(&request[1..]),
            b'h' => loop {
                std::hint::spin_loop();
            },
            b's' => std::thread::sleep(Duration::from_secs(60)),
            b'w' => {
                std::thread::sleep(Duration::from_millis(600));
                child::reply(b"late but idle");
            }
            b'm' => {
                let mut hoard = Vec::new();
                loop {
                    hoard.push(std::hint::black_box(vec![1u8; 1 << 20]));
                }
            }
            b'o' => child::reply(&deep(0).to_le_bytes()),
            b'g' => {
                std::hint::black_box(vec![1u8; 2 * MEMORY]);
                child::reply(b"had it");
            }
            b'l' => child::reply(&vec![0; 1 << 20]),
            b'q' => {
                std::thread::sleep(Duration::from_millis(300));
                break;
            }
            _ => break,
        }
    }
    std::process::exit(0);
}

#[allow(unconditional_recursion)]
fn deep(n: u64) -> u64 {
    std::hint::black_box(deep(std::hint::black_box(n + 1)) + n)
}

fn helper() -> Helper {
    let program = Program {
        path: std::env::current_exe().expect("own path"),
        arguments: ["the_helper_itself", "--exact", "--nocapture"]
            .map(Into::into)
            .to_vec(),
    };
    let mut helper = Helper::start(&program, MEMORY).expect("started");
    helper.greet(SOON).expect("greeting");
    helper
}

#[test]
fn it_answers_and_ends_with_its_input() {
    let mut helper = helper();
    for text in [&b"one"[..], b"", b"two"] {
        helper.send(frame(b'e', &[text]));
        let answer = helper.reply(1000, SOON).expect("answer");
        assert_eq!(parts(&answer), Some(vec![text]));
    }
    assert!(helper.close(Duration::from_secs(5)));
}

#[test]
fn a_hang_a_crash_and_greed_are_noticed() {
    let limit = Limit {
        work: Duration::from_millis(200),
        clock: Duration::from_secs(20),
    };
    for (kind, limit, fault) in [
        (b'h', limit, Fault::Late),
        // Without an end, so only where there is a cap.
        #[cfg(windows)]
        (b'm', SOON, Fault::Died),
        (b'o', SOON, Fault::Died),
        (b'l', SOON, Fault::Died), // longer than asked for
        (b'?', SOON, Fault::Died),
    ] {
        let mut helper = helper();
        helper.send(frame(kind, &[]));
        assert_eq!(helper.reply(1000, limit), Err(fault), "{}", kind as char);
        #[cfg(windows)]
        assert!(helper.most_memory() <= MEMORY);
    }
}

/// **There is no cap outside Windows yet** (KI-46). This test says so, and fails on the day there is one: then the
/// endless case above belongs there too.
#[test]
fn memory_is_capped_on_windows_only() {
    let mut helper = helper();
    helper.send(frame(b'g', &[]));
    let expected = if cfg!(windows) {
        Err(Fault::Died)
    } else {
        Ok(b"had it".to_vec())
    };
    assert_eq!(helper.reply(1000, SOON), expected);
}

/// Waiting is no work: only the outer bound ends it.
#[test]
#[cfg(windows)]
fn a_helper_that_waits_is_not_killed_for_it() {
    let limit = |clock| Limit {
        work: Duration::from_millis(100),
        clock: Duration::from_millis(clock),
    };
    let mut idle = helper();
    idle.send(frame(b'w', &[]));
    assert_eq!(
        idle.reply(1000, limit(10_000)).expect("answer"),
        b"late but idle"
    );
    idle.send(frame(b's', &[]));
    let start = Instant::now();
    assert_eq!(idle.reply(1000, limit(500)), Err(Fault::Late));
    assert!((500..5000).contains(&start.elapsed().as_millis()));
}

/// On a busy computer the one who asks gets its turn only when the late helper has ended. It was late all the same, and
/// spell-check does not blame a word for that.
#[test]
fn a_late_helper_that_ended_before_anybody_looked_was_late() {
    for (clock, fault) in [(50, Fault::Late), (60_000, Fault::Died)] {
        let mut helper = helper();
        let budget = helper.budget(Limit {
            work: Duration::from_secs(5),
            clock: Duration::from_millis(clock),
        });
        helper.send(frame(b'q', &[]));
        while helper.is_running() {
            std::thread::sleep(Duration::from_millis(5));
        }
        // Until its end has arrived here too.
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(helper.take(1, &budget), Err(fault));
    }
}

#[test]
fn a_full_pipe_holds_nobody_and_another_thread_can_end_it() {
    let mut hung = helper();
    hung.send(frame(b'h', &[]));
    hung.send(vec![0; 8 << 20]);
    let killer = hung.killer();
    let start = Instant::now();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        killer.kill();
    });
    assert_eq!(hung.reply(1000, SOON), Err(Fault::Died));
    assert!(start.elapsed() < Duration::from_secs(5));
}

#[test]
fn damaged_frames_are_refused() {
    assert_eq!(parts(b""), Some(vec![]));
    assert_eq!(parts(b"\x02\0\0\0ab"), Some(vec![&b"ab"[..]]));
    for bad in [&b"\x01"[..], b"\x02\0\0\0a", b"\xff\xff\xff\xffa"] {
        assert_eq!(parts(bad), None);
    }
}

#[test]
fn a_program_that_is_no_helper_is_refused() {
    let path = std::env::current_exe().expect("own path");
    let arguments = vec!["--list".into()];
    let mut other = Helper::start(&Program { path, arguments }, MEMORY).expect("started");
    assert_eq!(other.greet(SOON), Err(Fault::Died));
}
