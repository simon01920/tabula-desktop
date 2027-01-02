// SPDX-License-Identifier: AGPL-3.0-only
//! Written by the review of step 3 (`docs/reviews/2026-12-31-updates-step3.md`). Each test showed a defect found
//! there, repaired since.

use super::*;
use crate::updates::start::{Arguments, Installing, Kind as Start, begin};

fn waiting() -> Bench {
    let bench = Bench::new();
    bench.publish(&bench.release());
    assert_eq!(bench.tick().state, UpdateState::Ready);
    bench
}

fn answer(bench: &Bench, result: PreparedResult) {
    let token = lock(&bench.asked).last().expect("a question").token;
    bench.updates.prepared(token, result);
}

#[test]
fn a_guard_that_does_not_start_leaves_the_verified_file() {
    let bench = waiting();
    *lock(&bench.system.guard) = Err(UpdateError::Blocked);
    bench.updates.restart();
    answer(&bench, PreparedResult::Ready);
    let start = Instant::now();
    while bench.updates.status().state == UpdateState::Preparing {
        assert!(start.elapsed() < Duration::from_secs(60));
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(code(&bench.updates.status()), Some(UpdateError::Blocked));
    assert_eq!(bench.files().len(), 1);
    assert!(bench.record().held.is_empty());
}

#[test]
fn a_quit_that_something_unsaved_stops_shows_the_window() {
    let bench = waiting();
    bench.updates.quit();
    answer(&bench, PreparedResult::Unsaved);
    thread::sleep(Duration::from_millis(100));
    assert!(bench.system.steps().iter().any(|step| step == "show"));
}

#[test]
fn only_the_start_after_the_installation_is_hidden() {
    let [old, new] = ["0.4.0", "0.5.0"].map(|text| text.parse::<Version>().expect("version"));
    let mut record = Record {
        installing: Some(Installing {
            from: old,
            to: new.clone(),
            at: 0,
            occasion: start::Occasion::Tray,
        }),
        ..Record::default()
    };
    let arguments = Arguments {
        by_guard: false,
        is_plain: true,
    };
    let Start::Ordinary { is_hidden, .. } = begin(&mut record, &new, 5 * DAY, arguments) else {
        panic!("an ordinary start");
    };
    assert!(!is_hidden);
}

/// The real question to Windows, against its own list of this program's rights: `S-1-16-12288` and above is "high".
/// On an ordinary desktop this proves "no", on a hosted runner "yes".
#[cfg(windows)]
#[test]
fn administrator_rights_are_seen_as_windows_sees_them() {
    let app = tauri::test::mock_app();
    let computer = system::Computer {
        app: app.handle().clone(),
        profile: std::path::PathBuf::new(),
        tray: |_, _| {},
        minds_rights: true,
    };
    let windows = std::env::var("SystemRoot").expect("SystemRoot");
    let answer = std::process::Command::new(format!(r"{windows}\System32\whoami.exe"))
        .args(["/groups", "/fo", "csv"])
        .output()
        .expect("whoami");
    let groups = String::from_utf8_lossy(&answer.stdout);
    assert!(groups.contains("S-1-16-"), "{groups}");
    let is_high = ["S-1-16-12288", "S-1-16-16384"]
        .iter()
        .any(|level| groups.contains(level));
    println!("administrator: {is_high}");
    assert_eq!(system::System::is_administrator(&computer), is_high);
}
