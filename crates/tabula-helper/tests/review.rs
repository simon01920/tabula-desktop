// SPDX-License-Identifier: AGPL-3.0-only
//! Added by the independent review (docs/reviews/2027-01-01-spell-part1.md): an app that is killed takes a hung helper along.
#![cfg(windows)]

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use tabula_helper::{Helper, Limit, Program, child, frame};

const SOON: Limit = Limit {
    work: Duration::from_secs(5),
    clock: Duration::from_secs(20),
};

fn is_role(role: &str) -> bool {
    std::env::args().any(|word| word == "--exact") && std::env::args().any(|word| word == role)
}

/// Says its process ID, then hangs and never reads again.
#[test]
fn role_hung_helper() {
    if is_role("role_hung_helper") {
        child::begin();
        child::read(100);
        child::reply(&std::process::id().to_le_bytes());
        loop {
            std::hint::spin_loop();
        }
    }
}

#[test]
fn role_app() {
    if is_role("role_app") {
        let program = Program {
            path: std::env::current_exe().unwrap(),
            arguments: ["role_hung_helper", "--exact", "--nocapture"]
                .map(Into::into)
                .to_vec(),
        };
        let mut helper = Helper::start(&program, 64 << 20).unwrap();
        helper.greet(SOON).unwrap();
        helper.send(frame(b'x', &[]));
        let id = helper.reply(4, SOON).unwrap();
        println!("\nhelper {}", u32::from_le_bytes(id.try_into().unwrap()));
        std::io::stdout().flush().unwrap();
        std::thread::sleep(Duration::from_secs(60));
    }
}

fn is_alive(id: u32) -> bool {
    let filter = format!("PID eq {id}");
    let found = Command::new("tasklist")
        .args(["/FI", &filter, "/NH"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&found.stdout).contains(&id.to_string())
}

#[test]
fn review_a_killed_app_takes_a_hung_helper_along() {
    let mut app = Command::new(std::env::current_exe().unwrap())
        .args(["role_app", "--exact", "--nocapture"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(app.stdout.take().unwrap()).lines();
    let id = lines.find_map(|line| {
        line.unwrap()
            .strip_prefix("helper ")
            .map(|id| id.parse().unwrap())
    });
    let id: u32 = id.expect("an ID");
    assert!(is_alive(id));
    app.kill().unwrap();
    app.wait().unwrap();
    let start = Instant::now();
    while is_alive(id) {
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "the helper outlived the app"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}
