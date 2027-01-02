// SPDX-License-Identifier: AGPL-3.0-only
//! UPDATES §8, tests 9 to 13, as far as they need no installed app: the steps of an installation, the marks, the guard
//! and the recovery, with doubles for the system. The rest runs in CI: `tests/installed-update.mjs`.

use std::cell::RefCell;
use std::collections::VecDeque;

use super::*;
use crate::updates::core::MINUTE;
use crate::updates::recovery::{Ask, Choice, Repair, talk, texts_of};
use crate::updates::start::{AFTER_GUARD, Crashes, Installing, Kind as Start, Started, begin};

fn version(text: &str) -> Version {
    text.parse().expect("version")
}

/// 0.5.0 waits.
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

/// Until the given step was done.
fn steps(bench: &Bench, last: &str) -> Vec<String> {
    let mut all = Vec::new();
    for _ in 0..12_000 {
        all.extend(bench.system.steps());
        if all.iter().any(|step| step == last) {
            return all;
        }
        thread::sleep(Duration::from_millis(5));
    }
    panic!("no {last:?} in {all:?}: {:?}", bench.updates.status());
}

/// Nothing more happens.
fn quiet(bench: &Bench) -> Vec<String> {
    thread::sleep(Duration::from_millis(150));
    bench.system.steps()
}

/// Test 9: the order of the steps, for each occasion. The guard is there whenever Tabula has to come back.
#[test]
fn an_installation_takes_its_steps_in_order() {
    let normal = ["back up", "guard", "close", "installer"];
    let place = Place {
        x: 10,
        y: 20,
        width: 800,
        height: 600,
        is_maximized: false,
        path: "/tasks".to_owned(),
    };
    for reason in PrepareReason::ALL {
        let bench = waiting();
        *lock(&bench.system.place) = Some(place.clone());
        match reason {
            PrepareReason::Restart => drop(bench.updates.restart()),
            PrepareReason::Quit => bench.updates.quit(),
            PrepareReason::Tray => {
                bench.system.is_resting.store(true, Ordering::Relaxed);
                bench.updates.tick();
            }
        }
        answer(&bench, PreparedResult::Ready);
        let occasion = Occasion::from(*reason);
        let last = format!("leave {occasion:?}");
        let mut expected: Vec<_> = normal.map(str::to_owned).into();
        if *reason == PrepareReason::Quit {
            expected.remove(1);
        }
        expected.push(last.clone());
        assert_eq!(steps(&bench, &last), expected);
        let record = bench.record();
        let mark = record.installing.expect("mark");
        assert_eq!((mark.from, mark.to), (version("0.4.0"), version("0.5.0")));
        assert_eq!((mark.at, mark.occasion), (NOW * 1000, occasion));
        assert_eq!((record.start, record.place), (None, Some(place.clone())));
        // On disk, where the next start reads it.
        let kept = Record::load(&bench.directory.path().join("updates"));
        assert_eq!(kept.installing.map(|mark| mark.occasion), Some(occasion));
    }

    // At the next start: no question, and a window with the progress.
    let bench = waiting();
    bench.updates.install_at_once(Occasion::NextStart);
    let expected = [&normal[..], &["leave NextStart"]].concat();
    assert_eq!(bench.system.steps(), expected);
    assert!(lock(&bench.asked).is_empty());
}

/// Test 9: silent or with a progress window, for one user, and never with the old arguments.
#[test]
fn the_installer_gets_these_options() {
    let of = Occasion::installer_options;
    assert_eq!(of(Occasion::Restart), ["/S", "/R"]);
    assert_eq!(of(Occasion::Tray), ["/S", "/R"]);
    assert_eq!(of(Occasion::Quit), ["/S"]);
    assert_eq!(of(Occasion::NextStart), ["/P", "/R"]);
    assert_eq!(of(Occasion::Repair), ["/P", "/R"]);
    // An installer for the whole computer would ask for administrator rights.
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../../../tauri.conf.json")).expect("JSON");
    let mode = &config["bundle"]["windows"]["nsis"]["installMode"];
    assert!(
        mode.is_null() || mode == "currentUser",
        "null means currentUser"
    );
    assert!(config["bundle"]["windows"]["webviewInstallMode"].is_null());
    let minimum = &config["bundle"]["windows"]["nsis"]["minimumWebview2Version"];
    assert!(minimum.is_null(), "it would ask for administrator rights");
}

/// Test 9, "installer made to fail" and "guard blocked", as far as this process sees them.
#[test]
fn what_does_not_start_leaves_the_app_as_it_was() {
    // Refused by the system: everything is opened again.
    let bench = waiting();
    *lock(&bench.system.installer) = Err(UpdateError::Blocked);
    bench.updates.restart();
    answer(&bench, PreparedResult::Ready);
    assert_eq!(
        steps(&bench, "reopen"),
        ["back up", "guard", "close", "installer", "reopen"]
    );
    let status = wait(&bench, UpdateState::Failed);
    assert_eq!(code(&status), Some(UpdateError::Blocked));
    let record = bench.record();
    assert!(record.installing.is_none() && record.place.is_none());

    // No guard, no installation, and nothing was closed.
    for from_tray in [true, false] {
        let bench = waiting();
        *lock(&bench.system.guard) = Err(UpdateError::Blocked);
        if from_tray {
            bench.system.is_resting.store(true, Ordering::Relaxed);
            bench.updates.tick();
        } else {
            bench.updates.restart();
        }
        answer(&bench, PreparedResult::Ready);
        let status = wait(&bench, UpdateState::Failed);
        assert_eq!(code(&status), Some(UpdateError::Blocked));
        assert_eq!(bench.system.steps(), ["back up", "guard"]);
        assert!(bench.installed().is_empty() && bench.record().installing.is_none());
    }

    // Quitting ends the app also then.
    let bench = waiting();
    *lock(&bench.system.backup) = Err(UpdateError::Backup);
    bench.updates.quit();
    answer(&bench, PreparedResult::Ready);
    assert_eq!(steps(&bench, "end"), ["back up", "end"]);
    let bench = Bench::new();
    bench.updates.quit();
    assert_eq!(bench.system.steps(), ["end"], "nothing waits");
}

/// Test 10: an open form, a save that does not end, a backup that fails.
#[test]
fn nothing_unsaved_is_lost_and_the_update_waits() {
    for (result, expected) in [
        (PreparedResult::Unsaved, Some(UpdateError::Unsaved)),
        (PreparedResult::Cancelled, None),
    ] {
        let bench = waiting();
        bench.updates.quit();
        answer(&bench, result);
        let status = bench.updates.status();
        assert_eq!(
            (status.state, code(&status)),
            (UpdateState::Ready, expected)
        );
        // Neither installed nor ended. What keeps the app open is shown.
        let shown = if expected.is_some() {
            vec!["show"]
        } else {
            Vec::new()
        };
        assert_eq!(quiet(&bench), shown);
    }
    for error in [UpdateError::Busy, UpdateError::Backup] {
        let bench = waiting();
        *lock(&bench.system.backup) = Err(error);
        bench.updates.restart();
        answer(&bench, PreparedResult::Ready);
        let status = wait(&bench, UpdateState::Ready);
        assert_eq!(code(&status), Some(error));
        assert_eq!(quiet(&bench), ["back up"]);
        assert_eq!(bench.files().len(), 1, "it still waits");
    }
    // A question to the student brings the window, which may be closed.
    let bench = waiting();
    bench.updates.quit();
    answer(&bench, PreparedResult::Asking);
    assert_eq!(quiet(&bench), ["show"]);
    answer(&bench, PreparedResult::Ready);
    steps(&bench, "leave Quit");
}

/// Test 10: from the tray only while nobody needs the app, and once a day.
#[test]
fn from_the_tray_only_when_nobody_needs_it() {
    let bench = waiting();
    bench.updates.tick();
    assert!(lock(&bench.asked).is_empty(), "somebody uses it");
    bench.system.is_resting.store(true, Ordering::Relaxed);
    bench.updates.tick();
    assert_eq!(
        lock(&bench.asked).last().expect("question").reason,
        PrepareReason::Tray
    );
    answer(&bench, PreparedResult::Unsaved);
    assert_eq!(bench.updates.status().state, UpdateState::Ready);
    bench.pass(DAY - 1);
    bench.tick();
    assert_eq!(lock(&bench.asked).len(), 1, "once a day");
    bench.pass(1);
    bench.tick();
    assert_eq!(lock(&bench.asked).len(), 2);
}

/// Test 10: the window is opened during the steps.
#[test]
fn opening_the_window_stops_an_installation_from_the_tray() {
    // While the interface is asked.
    let from_tray = || {
        let bench = waiting();
        bench.system.is_resting.store(true, Ordering::Relaxed);
        bench.updates.tick();
        bench
    };
    let bench = from_tray();
    bench.updates.window_opened();
    let status = bench.updates.status();
    assert_eq!((status.state, code(&status)), (UpdateState::Ready, None));
    answer(&bench, PreparedResult::Ready);
    assert!(quiet(&bench).is_empty());

    // During the backup.
    let bench = from_tray();
    let updates = bench.updates.clone();
    *lock(&bench.system.meanwhile) = Some(Box::new(move || updates.window_opened()));
    answer(&bench, PreparedResult::Ready);
    assert_eq!(steps(&bench, "back up"), ["back up"]);
    assert!(quiet(&bench).is_empty());
    let status = bench.updates.status();
    assert_eq!((status.state, code(&status)), (UpdateState::Ready, None));
    assert!(bench.installed().is_empty() && bench.record().installing.is_none());

    // It does not stop one that the student asked for.
    let bench = waiting();
    let updates = bench.updates.clone();
    *lock(&bench.system.meanwhile) = Some(Box::new(move || updates.window_opened()));
    bench.updates.restart();
    answer(&bench, PreparedResult::Ready);
    steps(&bench, "leave Restart");
}

fn plain() -> Arguments {
    Arguments::read(["tabula".to_owned()].into_iter())
}

fn guarded() -> Arguments {
    Arguments::read(["tabula".to_owned(), AFTER_GUARD.to_owned()].into_iter())
}

fn ordinary(is_hidden: bool) -> Start {
    Start::Ordinary {
        is_hidden,
        failed: None,
        installs: false,
    }
}

fn mark(occasion: Occasion) -> Installing {
    Installing {
        from: version("0.4.0"),
        to: version("0.5.0"),
        at: 0,
        occasion,
    }
}

/// Tests 9 and 11: what the first start after an installation finds, whether that succeeded, failed or was killed.
#[test]
fn the_mark_tells_how_an_installation_ended() {
    let (old, new) = (version("0.4.0"), version("0.5.0"));
    for occasion in [
        Occasion::Restart,
        Occasion::Quit,
        Occasion::Tray,
        Occasion::NextStart,
    ] {
        let is_tray = occasion == Occasion::Tray;
        let begun = |current: &Version, now, arguments| {
            let mut record = Record {
                installing: Some(mark(occasion)),
                ..Record::default()
            };
            let kind = begin(&mut record, current, now, arguments);
            (kind, record)
        };
        // The new version starts, however young the mark is, and hidden where the old one was.
        for now in [0, 1, 10 * DAY] {
            let (kind, record) = begun(&new, now, plain());
            // Days later it is the student who starts it.
            assert_eq!(kind, ordinary(is_tray && now < DAY));
            assert!(record.installing.is_some(), "until it is healthy");
        }
        // The old one is told to wait, and leaves every mark alone.
        let (kind, record) = begun(&old, 3 * MINUTE - 1, plain());
        assert_eq!(kind, Start::Updating);
        assert!(
            record.start.is_none() && record.failures.is_empty() && record.installing.is_some()
        );
        // Later, or started by the guard, it is the sign of a failure.
        let failed = |is_hidden| Start::Ordinary {
            is_hidden,
            failed: Some(new.clone()),
            installs: false,
        };
        let (kind, record) = begun(&old, 3 * MINUTE, plain());
        assert_eq!(kind, failed(false), "the student opened it");
        assert_eq!((record.failures[&new], record.installing), (1, None));
        assert_eq!(begun(&old, 0, guarded()).0, failed(is_tray));
        // A third version was installed by hand.
        let (kind, record) = begun(&version("0.4.5"), DAY, plain());
        assert_eq!(kind, ordinary(false));
        assert!(record.failures.is_empty() && record.installing.is_none());
    }
}

/// The error after a failed installation, and the end after two.
#[test]
fn a_failed_installation_is_told_and_two_are_the_last() {
    let mut bench = waiting();
    let new = version("0.5.0");
    for (count, state) in [(1, UpdateState::Failed), (2, UpdateState::Manual)] {
        bench.start_again();
        bench.updates.step(|core, now| {
            core.record.failures.insert(new.clone(), count);
            core.failed_before(&new, now);
            None
        });
        let status = bench.updates.status();
        assert_eq!(status.state, state);
        assert_eq!(
            code(&status),
            (count == 1).then_some(UpdateError::Installer)
        );
    }
    assert!(bench.files().is_empty());
}

/// "Updated to …", and what is cleaned up.
#[test]
fn a_healthy_start_tells_about_the_update_once() {
    for (occasion, is_closed) in [(Occasion::Restart, false), (Occasion::Tray, true)] {
        let mut bench = Bench::new();
        let mut record = Record {
            installing: Some(Installing {
                from: version("0.3.0"),
                to: version("0.4.0"),
                ..mark(occasion)
            }),
            ..Record::default()
        };
        assert_eq!(
            begin(&mut record, &version("0.4.0"), 5, plain()),
            ordinary(is_closed)
        );
        let folder = bench.directory.path().join("updates");
        record.save(&folder).expect("saved");
        fs::write(folder.join(guard::FILE), "x").expect("a guard");
        bench.start_again();
        assert_eq!(bench.updates.status().updated_from, None, "not healthy yet");
        assert!(bench.record().start.is_some());
        bench.updates.healthy();
        let status = bench.updates.status();
        assert_eq!(status.updated_from.as_deref(), Some("0.3.0"));
        assert_eq!(status.updated_while_closed, is_closed);
        let record = bench.record();
        assert!(record.installing.is_none() && record.start.is_none() && record.crashes.is_none());
        assert!(bench.files().is_empty(), "the guard is gone");
        // Kept until the student has seen it.
        bench.start_again();
        assert!(bench.updates.status().updated_from.is_some());
        assert_eq!(bench.updates.seen().updated_from, None);
        bench.start_again();
        assert_eq!(bench.updates.status().updated_from, None);
    }
}

/// The fourth occasion: three days, and nobody waits for the window.
#[test]
fn the_next_start_installs_what_has_waited_long_enough() {
    let mut record = Record {
        known: Some(record::Known {
            envelope: String::new(),
            downloaded: true,
            scheduled: false,
            since: 0,
        }),
        ..Record::default()
    };
    let old = version("0.4.0");
    let mut installs = |now, arguments| match begin(&mut record, &old, now, arguments) {
        Start::Ordinary { installs, .. } => {
            record.start = None;
            installs
        }
        other => panic!("{other:?}"),
    };
    let link = Arguments::read(
        ["tabula", "sk.simondev.tabula.desktop://task/1"]
            .map(str::to_owned)
            .into_iter(),
    );
    assert!(!installs(3 * DAY - 1, plain()));
    assert!(installs(3 * DAY, plain()));
    assert!(!installs(3 * DAY, link), "a reminder was clicked");
    assert!(!installs(3 * DAY, guarded()), "it failed a moment ago");
}

/// Test 13: two abnormal ends of one version, and nothing else, lead to the recovery mode.
#[test]
fn two_crashes_in_a_row_and_no_false_alarm() {
    let (broken, repaired) = (version("0.4.0"), version("0.5.0"));
    let start = |record: &mut Record, version: &Version| begin(record, version, 0, plain());
    let mut record = Record::default();
    // A crash is a start without an orderly end.
    assert_eq!(start(&mut record, &broken), ordinary(false));
    assert_eq!(start(&mut record, &broken), ordinary(false));
    assert_eq!(start(&mut record, &broken), Start::Recovery);
    // "Start anyway" is one more start; if that fails too, the dialog is there again.
    record.crashes.as_mut().expect("crashes").count = 1;
    assert_eq!(start(&mut record, &broken), ordinary(false));
    assert_eq!(start(&mut record, &broken), Start::Recovery);
    // The repaired version begins with a clean sheet.
    assert_eq!(start(&mut record, &repaired), ordinary(false));
    assert_eq!(record.crashes, None);

    // One crash, then a start that ended in order before it was healthy (a quick close, or a shutdown after a start
    // without a window): the crash still counts, the orderly end does not.
    let mut record = Record::default();
    start(&mut record, &broken);
    start(&mut record, &broken);
    let mut core = Core::new(broken.clone(), record.clone(), UpdateState::Idle, 0);
    core.ended();
    assert_eq!(start(&mut core.record, &broken), ordinary(false));
    // A healthy one forgets everything.
    let mut core = Core::new(broken.clone(), core.record.clone(), UpdateState::Idle, 0);
    core.healthy();
    start(&mut core.record, &broken);
    assert_eq!(start(&mut core.record, &broken), ordinary(false));

    // Opening the window for the first time after a start without one is a start of its own.
    let mut core = Core::new(broken.clone(), Record::default(), UpdateState::Idle, 0);
    core.healthy();
    core.opening(7);
    let expected = Started {
        version: broken.clone(),
        at: 7,
        hidden: false,
    };
    assert_eq!(core.record.start, Some(expected));

    // Whatever somebody wrote into the file.
    let mut record = Record {
        crashes: Some(Crashes {
            version: broken.clone(),
            count: u32::MAX - 1,
        }),
        ..Record::default()
    };
    start(&mut record, &broken);
    assert_eq!(start(&mut record, &broken), Start::Recovery);
}

/// Test 13, "five clicks during a slow migration": whoever does not get the lock touches no mark.
#[test]
fn only_one_start_at_a_time_holds_the_lock() {
    let folder = tempfile::tempdir().expect("folder");
    let first = Lock::take(folder.path()).expect("a lock").expect("free");
    for _ in 0..5 {
        assert!(Lock::take(folder.path()).expect("no error").is_none());
    }
    let soon = Duration::from_millis(150);
    // Held, as by the recovery mode: this start ends. Not usable at all: it goes on without the lock.
    assert!(matches!(Lock::wait(folder.path(), soon), Ok(None)));
    let unusable = folder.path().join("a file");
    fs::write(&unusable, "").expect("written");
    assert!(Lock::wait(&unusable, soon).is_err());
    let path = folder.path().to_path_buf();
    let late = thread::spawn(move || Lock::wait(&path, Duration::from_secs(5)));
    thread::sleep(Duration::from_millis(150));
    drop(first);
    assert!(
        matches!(late.join().expect("thread"), Ok(Some(_))),
        "it was just being given back"
    );
}

/// The guard in a world of its own: what happens second by second.
struct Seconds {
    now: u32,
    /// When a Tabula holds the lock.
    held: Vec<std::ops::Range<u32>>,
    installs_until: u32,
    /// How long after its start the program holds the lock. `None`: it does not start.
    starts: Option<u32>,
    log: Vec<(u32, &'static str)>,
}

impl guard::World for Seconds {
    fn sleep(&mut self) {
        self.now += 1;
        assert!(self.now < 3_600, "it never ends");
    }
    fn is_held(&mut self) -> bool {
        self.held.iter().any(|range| range.contains(&self.now))
    }
    fn is_installing(&mut self) -> bool {
        self.now < self.installs_until
    }
    fn start(&mut self) -> bool {
        self.log.push((self.now, "start"));
        if let Some(after) = self.starts {
            self.held.push(self.now + after..u32::MAX);
        }
        self.starts.is_some()
    }
    fn give_up(&mut self) {
        self.log.push((self.now, "give up"));
    }
}

/// Tests 9 and 11: Tabula comes back whatever happens to the installer.
#[test]
fn the_guard_brings_tabula_back() {
    let watch = |held: &[(u32, u32)], installs_until, starts| {
        let mut world = Seconds {
            now: 0,
            held: held.iter().map(|(from, to)| *from..*to).collect(),
            installs_until,
            starts,
            log: Vec::new(),
        };
        guard::watch(&mut world);
        (world.log, world.now)
    };
    // The old one leaves after 2 s, the new one is there after 20.
    let (log, _) = watch(&[(0, 2), (20, u32::MAX)], 15, Some(1));
    assert!(log.is_empty());
    // The installation never began.
    assert!(watch(&[(0, u32::MAX)], 0, Some(1)).0.is_empty());
    // The installer failed or was killed: the old one comes back within four minutes.
    let (log, _) = watch(&[(0, 2)], 15, Some(1));
    assert!(matches!(log[..], [(at, "start")] if at < 240), "{log:?}");
    // A start that only says "is being updated" holds the lock for a moment. That is not Tabula.
    let (log, _) = watch(&[(0, 2), (30, 32), (60, 63)], 15, Some(1));
    assert!(matches!(log[..], [(_, "start")]), "{log:?}");
    // A slow installer is not disturbed, but not waited for without end.
    let (log, _) = watch(&[(0, 2)], 400, Some(1));
    assert!(matches!(log[..], [(at, "start")] if at >= 400), "{log:?}");
    let (log, _) = watch(&[(0, 2)], u32::MAX, Some(1));
    assert!(matches!(log[..], [(at, "start")] if at < 700), "{log:?}");
    // One that starts Tabula at the last moment.
    let (log, _) = watch(&[(0, 2), (184, u32::MAX)], 0, Some(1));
    assert!(log.is_empty(), "{log:?}");
    // Nothing starts any more.
    let (log, _) = watch(&[(0, 2)], 15, None);
    assert!(matches!(log[..], [(_, "start"), (_, "give up")]), "{log:?}");
}

/// The dialogs of the recovery mode, answered from a list.
struct Script {
    answers: RefCell<VecDeque<usize>>,
    said: RefCell<Vec<String>>,
    opened: RefCell<Vec<String>>,
}

impl Script {
    fn new(answers: &[usize]) -> Self {
        Script {
            answers: RefCell::new(answers.iter().copied().collect()),
            said: RefCell::default(),
            opened: RefCell::default(),
        }
    }
}

impl Ask for Script {
    fn ask(&self, text: &str, buttons: &[String]) -> usize {
        self.said.borrow_mut().push(format!("{text} {buttons:?}"));
        self.answers
            .borrow_mut()
            .pop_front()
            .expect("one more question")
    }
    fn open(&self, place: &str) {
        self.opened.borrow_mut().push(place.to_owned());
    }
}

/// Test 13: from the dialog to the installer, with the real search and download.
#[test]
fn the_recovery_dialog_finds_and_installs_a_repaired_version() {
    let bench = Bench::new();
    // Not this computer's stage: the recovery does not care. The other rules hold.
    lock(&bench.updates.0.core).record.stage = Some(100);
    let repair = Repairing {
        updates: bench.updates.clone(),
        found: Mutex::new(None),
    };
    let languages = ["en".to_owned()];
    let data = Path::new("the data");
    let run = |answers: &[usize]| {
        let script = Script::new(answers);
        let choice = talk(&script, &languages, Some(&repair), data);
        assert!(script.answers.borrow().is_empty());
        (choice, script.said.into_inner(), script.opened.into_inner())
    };

    let (choice, said, _) = run(&[1]);
    assert_eq!(choice, Choice::StartAnyway);
    assert!(
        said[0].starts_with("Tabula could not start twice in a row."),
        "{said:?}"
    );
    // More, then: the data, more, the download page, more, close.
    let (choice, _, opened) = run(&[2, 1, 2, 0, 2, 2]);
    assert_eq!(
        (choice, opened),
        (
            Choice::Leave,
            vec!["the data".to_owned(), RELEASES.to_owned()]
        )
    );

    // Nothing there, then nothing newer, then an old one that somebody serves again.
    bench.server.set(MANIFEST, Answer::Status(500));
    let (_, said, opened) = run(&[0, 0, 1]);
    assert!(
        said[1].starts_with("The new version could not be fetched."),
        "{said:?}"
    );
    assert_eq!(opened, [RELEASES]);
    bench.publish(&bench.release_of("0.4.0", NOW - 100));
    assert!(run(&[0, 1, 1]).1[1].starts_with("There is no newer version yet."));

    bench.publish(&bench.release_of("0.5.2", NOW).with("rollout", json!(1)));
    let (_, said, _) = run(&[0, 1, 1]);
    assert!(
        said[1].starts_with("Version 0.5.2 is available (1 MB)."),
        "{said:?}"
    );
    assert!(bench.installed().is_empty(), "not now");
    // Installing ends the program, so here it comes back as if it had failed.
    let (_, said, _) = run(&[0, 0, 1, 1]);
    assert!(
        said[2].starts_with("Tabula could not be updated."),
        "{said:?}"
    );
    assert_eq!(bench.installed(), [("0.5.2".to_owned(), BYTES)]);
    assert_eq!(
        bench.system.steps(),
        ["back up", "guard", "close", "installer", "leave Repair"]
    );
    assert_eq!(
        bench.record().installing.map(|mark| mark.occasion),
        Some(Occasion::Repair)
    );

    // The framework itself does not work: no search, the rest does.
    let script = Script::new(&[1, 2]);
    assert_eq!(
        talk(&script, &languages, None::<&dyn Repair>, data),
        Choice::Leave
    );
    assert!(!script.said.borrow()[0].contains("repaired"));
}

/// A manipulated file is not installed from the recovery either.
#[test]
fn the_recovery_verifies_like_everything_else() {
    let bench = Bench::new();
    bench.publish(&bench.release());
    bench.server.set(FILE, Answer::File(file(8)));
    let repair = Repairing {
        updates: bench.updates.clone(),
        found: Mutex::new(None),
    };
    assert_eq!(repair.look(), Ok(Some((version("0.5.0"), BYTES as i64))));
    assert_eq!(repair.install(), Err(()));
    assert!(bench.system.steps().is_empty() && bench.files().is_empty());
}

#[test]
fn the_recovery_speaks_all_languages_of_the_app() {
    let core = include_str!("../../../../src/lib/i18n/core.ts");
    let english = texts_of("en");
    assert_eq!(english.len(), 16);
    let tags = [
        "en-GB",
        "sk-SK",
        "cs",
        "de-AT",
        "fr",
        "hu",
        "ja-JP",
        "pl",
        "ro",
        "sr-Cyrl-RS",
        "sr-Latn-RS",
        "uk",
        "zh-Hans-CN",
    ];
    let mut titles = std::collections::BTreeSet::new();
    for tag in tags {
        let short = if tag.starts_with("sr-Latn") || tag.starts_with("zh") {
            &tag[..7]
        } else {
            &tag[..2]
        };
        assert!(core.contains(short), "{short}");
        let texts = texts_of(tag);
        assert!(texts.keys().eq(english.keys()), "{tag}");
        assert!(texts.values().all(|text| !text.is_empty()), "{tag}");
        assert!(
            ["{version}", "{size}"]
                .iter()
                .all(|part| texts["found"].contains(part)),
            "{tag}"
        );
        titles.insert(texts["title"].clone());
    }
    assert_eq!(titles.len(), tags.len());
    assert_eq!(texts_of("zh-TW"), english);
    assert_eq!(texts_of("tlh"), english);
}

/// The conditions of UPDATES §5.3 that the day decides, each broken in turn.
#[test]
fn nothing_may_be_due_when_the_tray_installs() {
    use crate::state::{calendar, fixture, zone};
    let data = fixture("secondary").expect("fixture");
    let calendar = calendar(
        zone(Some("Europe/Bratislava")),
        tabula_core::Weekday::Monday,
    );
    let is_free = |now, reminder: Option<i64>| {
        let today = crate::commands::today_view(&data, &calendar, now);
        system::nothing_is_due(&today, reminder.map(|after| now + after), now)
    };
    // Tuesday 2026-10-13: 10:20 in a lesson, 10:50 in a break, after school.
    let (lesson, pause, after) = (1_791_879_600_000, 1_791_881_400_000, 1_791_896_400_000);
    assert!(!is_free(lesson, None));
    assert!(!is_free(pause, None));
    assert!(is_free(after, None) && is_free(after, Some(10 * MINUTE + 1)));
    assert!(!is_free(after, Some(10 * MINUTE)));
    // 07:15 and the first lesson of the day.
    let morning = 1_791_868_500_000;
    let today = crate::commands::today_view(&data, &calendar, morning);
    let first = morning + today.until_next_ms.expect("a lesson");
    assert!(!is_free(first - 15 * MINUTE, None));
    assert!(is_free(first - 15 * MINUTE - 1, None));
}

/// Test 12, before the new version starts: the backup, and data that is all there when the installer does not start.
#[test]
fn the_backup_comes_first_and_the_data_can_be_opened_again() {
    let folder = tempfile::tempdir().expect("folder");
    let state = crate::state::AppState::open(folder.path(), Dev::default());
    let before = state.data().expect("data").settings.clone();
    assert_eq!(state.back_up(Duration::ZERO), Ok(true));
    let backups = tabula_store::backups(folder.path()).expect("backups");
    assert!(
        backups
            .iter()
            .any(|backup| backup.reason == tabula_store::Reason::Update)
    );
    state.pause();
    assert!(state.data().is_err());
    assert_eq!(state.back_up(Duration::ZERO), Ok(false), "closed");
    assert!(state.reopen().is_ok());
    assert_eq!(state.data().expect("data").settings, before);
    state.close();
}

/// Test 9, "a refused installer at the next start": security software does not let it run. The app opens as always, says
/// what happened, and does not try again at every start.
#[test]
fn a_refused_installer_at_the_next_start_leaves_a_working_app() {
    let old = version("0.4.0");
    let mut bench = waiting();
    let start = |record: &mut Record, now| begin(record, &old, now, plain());
    for attempt in [1, 2] {
        // What the process does: the marks, then the updates with the installation, then the app.
        bench.pass(4 * DAY);
        let now = bench.system.now.load(Ordering::Relaxed);
        let mut record = bench.record();
        let Start::Ordinary { installs, .. } = start(&mut record, now) else {
            panic!("an ordinary start");
        };
        assert!(installs, "attempt {attempt}");
        record
            .save(&bench.directory.path().join("updates"))
            .expect("saved");
        bench.start_again();
        *lock(&bench.system.installer) = Err(UpdateError::Blocked);
        bench.updates.install_at_once(Occasion::NextStart);
        assert_eq!(
            bench.system.steps(),
            ["back up", "guard", "close", "installer", "reopen"]
        );

        let status = bench.updates.status();
        let mut record = bench.record();
        assert!(
            record.installing.is_none(),
            "no later start is told to wait"
        );
        assert!(record.start.is_some(), "a crash from here on counts");
        if attempt == 1 {
            let error = status.error.expect("error");
            assert_eq!(status.state, UpdateState::Failed);
            assert_eq!((error.code, error.by_hand), (UpdateError::Blocked, false));
            assert_eq!(bench.files().len(), 1, "the file is not at fault");
            let again = start(&mut record, now + HOUR);
            assert!(matches!(
                again,
                Start::Ordinary {
                    installs: false,
                    failed: None,
                    ..
                }
            ));
        } else {
            assert_eq!(status.manual_reason, Some(ManualReason::RepeatedFailure));
        }
        bench.updates.healthy();
        assert_eq!(bench.updates.status().updated_from, None);
    }
}

/// The real window, tray and store of that start: there are none yet, and asking for them would end the program.
#[test]
fn closing_and_opening_again_works_before_the_app_is_there() {
    let bench = Bench::new();
    let folder = tempfile::tempdir().expect("folder");
    let computer = system::Computer {
        app: bench.system.app.clone(),
        profile: folder.path().join("profile"),
        tray: |_, _| panic!("a tray icon before the app"),
        minds_rights: true,
    };
    assert_eq!(computer.back_up(), Ok(()));
    assert_eq!(computer.place(), None);
    computer.close();
    computer.reopen();
    assert!(!computer.is_resting(Duration::ZERO));
}

/// A guard that does not start says nothing about the file: it waits, and installs when the guard starts again.
#[test]
fn after_a_guard_that_did_not_start_the_next_day_works() {
    let bench = waiting();
    *lock(&bench.system.guard) = Err(UpdateError::Blocked);
    bench.updates.restart();
    answer(&bench, PreparedResult::Ready);
    wait(&bench, UpdateState::Failed);
    bench.system.steps();
    *lock(&bench.system.guard) = Ok(());
    bench.pass(DAY + HOUR);
    assert_eq!(bench.tick().state, UpdateState::Ready);
    assert_eq!(bench.server.hits(FILE), 1, "not fetched again");
    bench.updates.restart();
    answer(&bench, PreparedResult::Ready);
    steps(&bench, "leave Restart");
}

/// A Tabula with administrator rights never starts an installer, on no occasion. It fetches nothing either, and says how to
/// update; what waited still waits for a Tabula with ordinary rights.
#[test]
fn with_administrator_rights_nothing_is_ever_installed() {
    let is_stopped = |bench: &Bench| {
        let status = bench.updates.status();
        assert_eq!(status.state, UpdateState::Manual);
        assert_eq!(status.manual_reason, Some(ManualReason::Administrator));
        assert_eq!(offered(&status), Some("0.5.0"));
        assert!(bench.installed().is_empty() && lock(&bench.asked).is_empty());
    };
    // Something waits from an ordinary start.
    let mut bench = waiting();
    bench.system.is_administrator.store(true, Ordering::Relaxed);
    bench.system.is_resting.store(true, Ordering::Relaxed);
    bench.start_again();
    is_stopped(&bench);
    bench.updates.restart();
    bench.updates.download();
    bench.pass(4 * DAY);
    bench.tick();
    bench.check();
    is_stopped(&bench);
    bench.set((true, false, Channel::Stable));
    bench.set((true, true, Channel::Stable));
    is_stopped(&bench);
    bench.updates.install_at_once(Occasion::NextStart);
    is_stopped(&bench);
    assert!(bench.system.steps().is_empty(), "nothing was touched");
    // Quitting still ends the app.
    bench.updates.quit();
    assert_eq!(bench.system.steps(), ["end"]);
    assert_eq!(bench.server.hits(FILE), 1);
    // Also not after an installation that had failed before.
    bench.updates.step(|core, now| {
        core.failed_before(&version("0.5.0"), now);
        None
    });
    bench.updates.download();
    bench.updates.restart();
    assert_eq!(bench.updates.status().state, UpdateState::Failed);
    assert_eq!(bench.server.hits(FILE), 1);
    // Ordinary rights again: it is there.
    bench
        .system
        .is_administrator
        .store(false, Ordering::Relaxed);
    bench.start_again();
    assert_eq!(bench.updates.status().state, UpdateState::Ready);

    // Nothing waits yet: found, not fetched, also not on a click or as "Update now".
    let mut bench = Bench::new();
    bench.system.is_administrator.store(true, Ordering::Relaxed);
    bench.start_again();
    bench.publish(&bench.release().with("securityMinimum", json!("0.5.0")));
    bench.tick();
    bench.updates.restart();
    bench.updates.download();
    bench.pass(HOUR);
    bench.tick();
    is_stopped(&bench);
    bench.start_again();
    is_stopped(&bench);
    assert_eq!(bench.server.hits(FILE), 0);
    bench
        .system
        .is_administrator
        .store(false, Ordering::Relaxed);
    bench.start_again();
    assert_eq!(bench.tick().state, UpdateState::Ready);

    // Should the state machine ever be wrong: the last barrier.
    let bench = waiting();
    bench.updates.restart();
    bench.system.is_administrator.store(true, Ordering::Relaxed);
    answer(&bench, PreparedResult::Ready);
    wait(&bench, UpdateState::Failed);
    assert!(bench.system.steps().is_empty() && bench.installed().is_empty());
}

/// The same in the recovery mode, with the way out by hand.
#[test]
fn the_recovery_with_administrator_rights_shows_the_download_page() {
    let bench = Bench::new();
    bench.system.is_administrator.store(true, Ordering::Relaxed);
    bench.publish(&bench.release());
    let repair = Repairing {
        updates: bench.updates.clone(),
        found: Mutex::new(None),
    };
    let script = Script::new(&[0, 0, 1]);
    let choice = talk(
        &script,
        &["en".to_owned()],
        Some(&repair),
        Path::new("data"),
    );
    assert_eq!(choice, Choice::StartAnyway);
    let said = script.said.into_inner();
    assert!(
        said[1].starts_with("Start Tabula normally to update."),
        "{said:?}"
    );
    assert_eq!(script.opened.into_inner(), [RELEASES]);
    assert_eq!(repair.install(), Err(()));
    assert_eq!(bench.server.hits(FILE), 0);
    assert!(bench.system.steps().is_empty());
}
