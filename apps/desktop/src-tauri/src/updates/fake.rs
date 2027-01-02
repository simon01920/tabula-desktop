// SPDX-License-Identifier: AGPL-3.0-only
//! `TABULA_UPDATE_FAKE=<state>`: every state that UPDATES §6 draws, for building the interface without a server. The
//! commands work and lead on as in the real thing, on the same state machine; nothing is fetched, written or installed.

use std::collections::BTreeMap;
use std::thread;
use std::time::Duration;

use semver::Version;

use super::Updates;
use super::core::{Candidate, Core, DAY, HOUR, Work};
use super::record::Record;
use super::status::*;

pub const STATES: &[&str] = &[
    "idle",
    "checking",
    "available",
    "metered",
    "downloading",
    "quiet",
    "ready",
    "scheduled",
    "preparing",
    "offline",
    "server",
    "clock",
    "download",
    "verification",
    "disk-space",
    "installer",
    "blocked",
    "internal",
    "unsaved",
    "busy",
    "backup",
    "not-writable",
    "repeated-failure",
    "keys",
    "administrator",
    "security",
    "security-offline",
    "updated",
    "updated-while-closed",
    "no-news",
    "daily-off",
    "disabled",
];

const BYTES: i64 = 14_680_064;
const PIECES: i64 = 20;

fn candidate(is_urgent: bool) -> Candidate {
    let version = if is_urgent { "1.4.1" } else { "1.4.0" };
    let mut lines = vec![
        "Search is faster",
        "The week view shows cancelled lessons",
        "Fixes for the exam list",
    ];
    if is_urgent {
        lines.insert(0, "Closes a security problem");
    } else {
        lines.push("Long subject names no longer overlap");
    }
    let lines: Vec<String> = lines.into_iter().map(str::to_owned).collect();
    let slovak = lines.iter().map(|line| format!("(sk) {line}")).collect();
    Candidate {
        notes: BTreeMap::from([("en".to_owned(), lines.clone()), ("sk".to_owned(), slovak)]),
        offer: UpdateOffer {
            version: version.to_owned(),
            channel: Channel::Stable,
            bytes: BYTES,
            lines,
            lines_language: "en".to_owned(),
            published_at: 1_791_800_000_000,
            security: is_urgent,
        },
        version: version.parse().expect("a version"),
        envelope: String::new(),
    }
}

/// `None`: there is no such state.
pub fn core(name: &str, now: i64) -> Option<Core> {
    use UpdateError::*;
    let problem = |code| UpdateProblem::new(code);
    let mut record = Record {
        last_success: Some(now - HOUR),
        ..Record::default()
    };
    record.remember(Channel::Stable, "fake", (now - 3 * DAY) / 1000);
    match name {
        "security" | "security-offline" => record.security_minimum = Some(Version::new(1, 4, 1)),
        "updated" => record.updated_from = Some("1.3.1".to_owned()),
        "updated-while-closed" => {
            record.updated_from = Some("1.3.1".to_owned());
            record.updated_while_closed = true;
        }
        "no-news" => {
            record = Record {
                last_success: Some(now - 40 * DAY),
                ..Record::default()
            };
            record.remember(Channel::Stable, "fake", (now - 45 * DAY) / 1000);
        }
        "daily-off" => record.daily_check = false,
        "available" | "metered" | "quiet" => record.automatic = name != "available",
        _ => {}
    }
    let state = if name == "disabled" {
        UpdateState::Disabled
    } else {
        UpdateState::Idle
    };
    let mut core = Core::new(Version::new(1, 3, 2), record, state, 0);
    let is_urgent = name.starts_with("security");
    let found = candidate(is_urgent);
    let always = || true;
    let never = || false;
    let ready = |core: &mut Core| {
        core.fake_found(found.clone(), now, &never);
        core.downloaded(core.run, now);
    };
    let failed = |core: &mut Core, problem| {
        core.fake_found(found.clone(), now, &never);
        core.download_failed(core.run, problem, now);
    };
    match name {
        "idle" | "updated" | "updated-while-closed" | "no-news" | "daily-off" | "disabled" => {}
        "checking" => drop(core.check()),
        "available" | "metered" => drop(core.fake_found(found, now, &always)),
        "security" => {
            core.record.automatic = false;
            core.show_record();
            core.fake_found(found, now, &never);
        }
        "security-offline" => failed(&mut core, problem(Offline)),
        "quiet" => {
            core.fake_found(found, now, &never);
            core.progress(core.run, BYTES * 43 / 100);
        }
        "downloading" => {
            core.fake_found(found, now, &always);
            core.download();
            core.progress(core.run, BYTES * 43 / 100);
        }
        "ready" => ready(&mut core),
        "scheduled" => {
            ready(&mut core);
            core.later(now);
        }
        "preparing" => {
            ready(&mut core);
            core.restart(now);
        }
        "unsaved" | "busy" | "backup" => {
            ready(&mut core);
            core.restart(now);
            let code = match name {
                "unsaved" => Unsaved,
                "busy" => Busy,
                _ => Backup,
            };
            drop(core.install_failed(core.run, code, now));
        }
        "installer" | "blocked" | "internal" => {
            ready(&mut core);
            core.restart(now);
            let code = match name {
                "installer" => Installer,
                "blocked" => Blocked,
                _ => Internal,
            };
            drop(core.install_failed(core.run, code, now));
        }
        "server" | "clock" => {
            core.check();
            core.missed(core.run, if name == "clock" { Clock } else { Server }, now);
        }
        "offline" => failed(&mut core, problem(Offline)),
        "download" => failed(&mut core, problem(Download)),
        "verification" => failed(&mut core, problem(Verification)),
        "disk-space" => failed(
            &mut core,
            UpdateProblem {
                needed_bytes: Some(3 * BYTES + 209_715_200),
                free_bytes: Some(104_857_600),
                ..problem(DiskSpace)
            },
        ),
        "not-writable" => drop(core.by_hand(Some(found), ManualReason::NotWritable)),
        "repeated-failure" => drop(core.by_hand(Some(found), ManualReason::RepeatedFailure)),
        "administrator" => drop(core.by_hand(Some(found), ManualReason::Administrator)),
        "keys" => drop(core.by_hand(Some(found), ManualReason::Keys)),
        _ => return None,
    }
    Some(core)
}

/// Does what the real thing would do, in a time that can be watched. `step`: of one piece of the download.
pub fn perform(updates: &Updates, work: Work, run: u64, step: Duration) {
    let updates = updates.clone();
    thread::spawn(move || match work {
        Work::Check => {
            thread::sleep(step * 5);
            updates.step(|core, now| core.fake_checked(run, candidate(false), now));
        }
        Work::Download(_) => {
            for piece in 1..=PIECES {
                thread::sleep(step);
                updates.step(|core, _| {
                    core.progress(run, BYTES * piece / PIECES);
                    None
                });
            }
            updates.step(|core, now| core.downloaded(run, now));
        }
        // `Updates::perform` has done them, as in the real thing.
        Work::Prepare(_) | Work::Wait(_) | Work::End => {}
        Work::Install(..) => {
            thread::sleep(step * 5);
            updates.step(|core, now| core.install_failed(run, UpdateError::Busy, now));
        }
    });
}

/// For "What's new".
pub fn past() -> Vec<super::Past> {
    let notes = |line: &str| BTreeMap::from([("en".to_owned(), vec![line.to_owned()])]);
    vec![
        super::Past {
            version: "1.3.2".to_owned(),
            published_at: 1_790_600_000_000,
            notes: notes("The timetable opens on the right week"),
        },
        super::Past {
            version: "1.3.1".to_owned(),
            published_at: 1_789_400_000_000,
            notes: notes("Tasks can be sorted by subject"),
        },
    ]
}
