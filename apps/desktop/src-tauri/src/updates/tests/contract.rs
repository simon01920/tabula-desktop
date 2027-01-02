// SPDX-License-Identifier: AGPL-3.0-only
//! Test 17, the part of the contract: every command in every state, and the transitions of UPDATES §5.6 that need no
//! server. The states are those of `TABULA_UPDATE_FAKE`.

use super::super::fake::STATES;
use super::*;
use UpdateError::*;
use UpdateState::*;

const AT: i64 = NOW * 1000;

fn core(name: &str) -> Core {
    fake::core(name, AT).unwrap_or_else(|| panic!("{name}"))
}

fn never() -> bool {
    false
}

/// A newer version than the fake one, 1.4.0.
fn newer(core: &Core) -> Candidate {
    let mut found = core.candidate_shown().expect("candidate");
    found.version = Version::new(1, 5, 0);
    found.offer.version = "1.5.0".to_owned();
    found
}

#[test]
fn the_fake_shows_every_state_and_error() {
    let expected = |name: &str| match name {
        "metered" | "security" => (Available, None),
        "quiet" => (Downloading, None),
        "unsaved" => (Ready, Some(Unsaved)),
        "busy" => (Ready, Some(Busy)),
        "backup" => (Ready, Some(Backup)),
        "offline" | "security-offline" => (Failed, Some(Offline)),
        "server" => (Failed, Some(Server)),
        "clock" => (Failed, Some(Clock)),
        "download" => (Failed, Some(Download)),
        "verification" => (Failed, Some(Verification)),
        "disk-space" => (Failed, Some(DiskSpace)),
        "installer" => (Failed, Some(Installer)),
        "blocked" => (Failed, Some(Blocked)),
        "internal" => (Failed, Some(Internal)),
        "not-writable" | "repeated-failure" | "keys" | "administrator" => (Manual, None),
        "updated" | "updated-while-closed" | "no-news" | "daily-off" => (Idle, None),
        name => {
            let state = UpdateState::ALL
                .iter()
                .find(|state| format!("{state:?}").to_lowercase() == name);
            (*state.unwrap_or_else(|| panic!("{name}")), None)
        }
    };
    let mut states = Vec::new();
    let mut errors = Vec::new();
    for name in STATES {
        let status = core(name).status;
        assert_eq!((status.state, code(&status)), expected(name), "{name}");
        assert_eq!(
            status.offer.is_some(),
            !matches!(status.state, Idle | Checking | Disabled)
                && !matches!(*name, "server" | "clock"),
            "{name}"
        );
        assert_eq!(
            status.progress.is_some(),
            status.state == Downloading,
            "{name}"
        );
        states.push(status.state);
        errors.extend(code(&status));
    }
    assert!(UpdateState::ALL.iter().all(|state| states.contains(state)));
    assert!(UpdateError::ALL.iter().all(|error| errors.contains(error)));
    assert!(fake::core("nonsense", AT).is_none());
    assert_eq!(
        core("metered").status.wait_reason,
        Some(WaitReason::Metered)
    );
    assert!(core("quiet").status.quiet && !core("downloading").status.quiet);
    assert!(
        core("security").status.security.is_some()
            && core("security-offline").status.security.is_some()
    );
    assert!(core("updated-while-closed").status.updated_while_closed);
    assert!(!core("daily-off").status.automatic_available);
}

/// The commands of the fake lead on, so that the interface can be tried by hand.
#[test]
fn the_fake_goes_all_the_way_and_installs_nothing() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let tell: Tell = {
        let asked = asked.clone();
        Box::new(move |out| {
            if let Out::Prepare(question) = out {
                lock(&asked).push(question.clone());
            }
        })
    };
    let updates = Updates::with(
        Kind::Fake(Duration::from_millis(1)),
        core("idle"),
        tell,
        None,
    );
    let wait = |state| {
        for _ in 0..12_000 {
            if updates.status().state == state {
                return updates.status();
            }
            thread::sleep(Duration::from_millis(5));
        }
        panic!("never {state:?}")
    };
    assert_eq!(updates.check().state, Checking);
    wait(Ready);
    assert_eq!(updates.later().state, Scheduled);
    assert_eq!(updates.restart().state, Preparing);
    let token = lock(&asked)[0].token;
    updates.prepared(token, PreparedResult::Ready);
    assert_eq!(code(&wait(Scheduled)), Some(Busy));
    let versions: Vec<_> = updates
        .notes("en")
        .into_iter()
        .map(|entry| entry.version)
        .collect();
    assert_eq!(versions, ["1.4.0", "1.3.2", "1.3.1"]);
}

/// The student closes the window while the page is still loading: nobody hears the question, so it has to come again.
/// Before, a page that came a moment later was never asked, and the app stayed open for ten seconds, the fake for ever.
#[test]
fn a_page_that_comes_late_still_hears_the_question() {
    let (sender, asked) = std::sync::mpsc::channel();
    let sender = Mutex::new(sender);
    let tell: Tell = Box::new(move |out| {
        let said = match out {
            Out::Prepare(question) => Some(question.token),
            Out::End => None,
            _ => return,
        };
        let _ = lock(&sender).send(said);
    });
    let step = Duration::from_millis(1);
    let updates = Updates::with(Kind::Fake(step), core("ready"), tell, None);
    let hear = || asked.recv_timeout(Duration::from_secs(60)).expect("word");
    updates.quit();
    let missed = hear().expect("a question");
    updates.quit(); // and closes it again
    assert_eq!(hear(), Some(missed), "the same question once more");
    updates.prepared(missed, PreparedResult::Ready);
    while hear().is_some() {}
    // A page that says nothing at all does not keep the app open, in the fake either.
    updates.quit();
    while hear().is_some() {}
}

/// The page with the question is gone: loaded again, say. Closing the window asks anew instead of waiting ten minutes.
#[test]
fn closing_again_while_the_student_is_asked_asks_again() {
    for reason in [PrepareReason::Quit, PrepareReason::Restart] {
        let mut core = core("ready");
        core.prepare(reason, AT);
        assert_eq!(
            core.prepared(1, PreparedResult::Asking),
            Some(Work::Wait(1))
        );
        let Some(Work::Prepare(question)) = core.quit(AT) else {
            panic!("not asked");
        };
        assert_eq!((question.token, question.reason), (2, PrepareReason::Quit));
        assert_eq!(
            core.prepared(1, PreparedResult::Ready),
            None,
            "the old one is over"
        );
        let work = core.prepared(2, PreparedResult::Ready);
        assert!(matches!(work, Some(Work::Install(_, Occasion::Quit))));
    }
}

/// The table of commands: where each is allowed, and that it changes nothing anywhere else.
#[test]
fn every_command_in_every_state() {
    for name in STATES {
        let before = core(name);
        let (state, error) = (before.status.state, code(&before.status));
        let has_offer = before.status.offer.is_some();
        let is_urgent = name.starts_with("security");
        let unchanged = |after: &Core, work: Option<Work>, command: &str| {
            assert_eq!(after.status, before.status, "{command} in {name}");
            assert_eq!(after.record, before.record, "{command} in {name}");
            assert_eq!((after.run, work), (before.run, None), "{command} in {name}");
        };

        let mut after = core(name);
        let work = after.check();
        if matches!(state, Idle | Available | Failed | Manual) {
            assert_eq!(
                (after.status.state, work),
                (Checking, Some(Work::Check)),
                "{name}"
            );
            assert!(after.status.checked_by_hand && after.status.error.is_none());
        } else {
            unchanged(&after, work, "check");
        }

        let mut after = core(name);
        let work = after.download();
        let again = [Offline, Server, Clock, Download, Verification, DiskSpace];
        if state == Available
            || error.is_some_and(|error| state == Failed && again.contains(&error))
        {
            let expected = if has_offer { Downloading } else { Checking };
            assert_eq!(after.status.state, expected, "{name}");
            assert!(work.is_some() && !after.status.quiet && !after.status.then_restart);
        } else {
            unchanged(&after, work, "download");
        }

        let mut after = core(name);
        after.later(AT);
        match state {
            Ready => {
                assert_eq!(after.status.state, Scheduled);
                assert!(
                    after
                        .record
                        .known
                        .as_ref()
                        .is_some_and(|known| known.scheduled)
                );
            }
            Available => assert!(after.status.state == Available && after.status.hidden),
            _ => unchanged(&after, None, "later"),
        }

        let mut after = core(name);
        let work = after.restart(AT);
        if matches!(state, Ready | Scheduled) {
            assert_eq!(after.status.state, Preparing);
            assert!(matches!(work, Some(Work::Prepare(_))), "{name}");
        } else if is_urgent && matches!(state, Available | Failed) {
            assert!(
                after.status.state == Downloading && after.status.then_restart,
                "{name}"
            );
            assert!(matches!(work, Some(Work::Download(_))));
        } else {
            unchanged(&after, work, "restart");
        }

        for (token, result) in PreparedResult::ALL
            .iter()
            .flat_map(|result| [(1, *result), (99, *result)])
        {
            let mut after = core(name);
            let work = after.prepared(token, result);
            if state == Preparing && token == 1 {
                match result {
                    PreparedResult::Ready => assert!(matches!(work, Some(Work::Install(..)))),
                    PreparedResult::Unsaved => assert_eq!(code(&after.status), Some(Unsaved)),
                    PreparedResult::Cancelled => {
                        assert_eq!((after.status.state, code(&after.status)), (Ready, None))
                    }
                    PreparedResult::Asking => {
                        assert_eq!(work, Some(Work::Wait(1)));
                        assert_eq!(after.status.state, Preparing);
                    }
                }
            } else {
                unchanged(&after, work, "prepared");
            }
        }

        let other = UpdateOptions {
            automatic: false,
            daily_check: true,
            channel: Channel::Beta,
        };
        let mut after = core(name);
        let work = after.set_options(&other, AT, &never);
        if state == Preparing {
            unchanged(&after, work, "options");
        } else {
            assert_eq!(
                (after.status.options.channel, after.record.channel),
                (Channel::Beta, Channel::Beta)
            );
            // The other channel is looked at, except in a build that never looks.
            assert_eq!(work, (state != Disabled).then_some(Work::Check), "{name}");
        }

        let mut after = core(name);
        after.seen();
        assert!(after.status.updated_from.is_none() && !after.status.updated_while_closed);
        assert_eq!(after.status.state, state);
    }
}

#[test]
fn a_check_ends_where_the_table_says() {
    // By itself: back to where it was. By hand: `failed`.
    for name in [
        "idle",
        "available",
        "not-writable",
        "verification",
        "ready",
        "scheduled",
    ] {
        let mut core = core(name);
        core.record.daily_check = true;
        core.record.automatic = false;
        core.show_record();
        let (state, error) = (core.status.state, core.status.error.clone());
        assert_eq!(core.tick(AT + 2 * DAY, &never), Some(Work::Check), "{name}");
        let is_silent = matches!(state, Ready | Scheduled);
        assert_eq!(core.status.state, if is_silent { state } else { Checking });
        core.missed(core.run - 1, Server, AT);
        assert!(core.is_looking(), "an old answer does not count");
        core.missed(core.run, Server, AT + 2 * DAY);
        assert_eq!(
            (core.status.state, core.status.error.clone()),
            (state, error),
            "{name}"
        );
        if !is_silent {
            core.check();
            core.missed(core.run, Offline, AT);
            assert_eq!(
                (core.status.state, code(&core.status)),
                (Failed, Some(Offline))
            );
        }
    }
}

#[test]
fn a_newer_version_replaces_the_one_that_waits() {
    for name in ["ready", "scheduled"] {
        let mut asking = core(name);
        asking.record.automatic = false;
        asking.show_record();
        let found = newer(&asking);
        asking.fake_found(found, AT, &never);
        assert_eq!(
            (asking.status.state, offered(&asking.status)),
            (Available, Some("1.5.0"))
        );
        assert_eq!(asking.stored_version(), None);

        let mut core = core(name);
        let found = newer(&core);
        core.fake_found(found, AT, &never);
        assert_eq!(core.status.state, Downloading);
        // Until it is there, the old file stays: a restart of the app finds it again.
        assert_eq!(core.stored_version(), Some(&Version::new(1, 4, 0)));
        assert!(
            core.record
                .known
                .as_ref()
                .is_some_and(|known| known.downloaded)
        );
        core.downloaded(core.run, AT);
        assert_eq!(
            (core.status.state, core.stored_version()),
            (Ready, Some(&Version::new(1, 5, 0)))
        );
    }
}

#[test]
fn later_hides_an_available_version_for_three_days_or_until_a_newer_one() {
    let mut hidden = core("metered");
    hidden.later(AT);
    hidden.tick(AT + 3 * DAY - 1, &|| true);
    assert!(hidden.status.hidden || hidden.is_looking());
    let mut over = core("metered");
    over.record.last_success = Some(AT + 3 * DAY - 2);
    over.later(AT);
    over.tick(AT + 3 * DAY - 1, &|| true);
    assert!(over.status.hidden);
    over.tick(AT + 3 * DAY, &|| true);
    assert!(!over.status.hidden && over.status.state == Available);

    hidden.fake_found(newer(&hidden), AT, &|| true);
    assert!(!hidden.status.hidden);
}

#[test]
fn the_question_before_an_installation_has_one_answer_or_a_time_limit() {
    for (name, reason) in [
        ("ready", PrepareReason::Quit),
        ("scheduled", PrepareReason::Tray),
    ] {
        let mut core = core(name);
        let before = core.status.state;
        let Some(Work::Prepare(question)) = core.prepare(reason, AT) else {
            panic!("no question");
        };
        assert_eq!((question.reason, question.deadline), (reason, AT + PREPARE));
        assert_eq!(core.prepare(reason, AT), None);
        core.unanswered(question.token, false);
        assert_eq!(
            (core.status.state, code(&core.status)),
            (before, Some(Busy))
        );
        assert_eq!(
            core.prepared(question.token, PreparedResult::Ready),
            None,
            "too late"
        );

        let Some(Work::Prepare(question)) = core.prepare(reason, AT) else {
            panic!("no question");
        };
        assert!(
            core.prepared(question.token, PreparedResult::Ready)
                .is_some()
        );
        assert_eq!(core.prepared(question.token, PreparedResult::Unsaved), None);
        core.unanswered(question.token, false);
        assert_eq!(core.status.state, Preparing);
    }
    assert_eq!(core("idle").prepare(PrepareReason::Quit, AT), None);
}

/// `automatic` depends on `dailyCheck`, and the student's choice survives it.
#[test]
fn the_two_switches() {
    let options = |automatic, daily_check| UpdateOptions {
        automatic,
        daily_check,
        channel: Channel::Stable,
    };
    let mut core = core("idle");
    let set = |core: &mut Core, automatic, daily_check| {
        core.set_options(&options(automatic, daily_check), AT, &never);
        let shown = core.status.options.clone();
        (
            shown.automatic,
            shown.daily_check,
            core.status.automatic_available,
            core.record.automatic,
        )
    };
    assert_eq!(set(&mut core, true, false), (false, false, false, true));
    // What the interface now shows as "off" must not be stored.
    assert_eq!(set(&mut core, false, false), (false, false, false, true));
    assert_eq!(set(&mut core, false, true), (true, true, true, true));
    assert_eq!(set(&mut core, false, true), (false, true, true, false));
    assert_eq!(set(&mut core, false, false), (false, false, false, false));
    assert_eq!(set(&mut core, true, true), (false, true, true, false));

    // Nothing by itself while the daily check is off.
    let mut off = super::contract::core("daily-off");
    assert_eq!(off.tick(AT + 100 * DAY, &never), None);
    let mut failed = super::contract::core("daily-off");
    failed.check();
    failed.missed(failed.run, Offline, AT);
    assert_eq!(
        failed
            .status
            .error
            .as_ref()
            .and_then(|error| error.retry_at),
        None
    );
    assert_eq!(failed.tick(AT + 100 * DAY, &never), None);
}

/// `asking`: the ten seconds no longer count, and the student has ten minutes.
#[test]
fn a_question_to_the_student_stops_the_short_limit() {
    use PreparedResult::*;
    for reason in [PrepareReason::Restart, PrepareReason::Quit] {
        for (answer, expected) in [
            (Some(Ready), (Preparing, None)),
            (
                Some(Unsaved),
                (UpdateState::Ready, Some(UpdateError::Unsaved)),
            ),
            (Some(Cancelled), (UpdateState::Ready, None)),
            (None, (UpdateState::Ready, Some(UpdateError::Unsaved))),
        ] {
            let mut core = core("ready");
            core.prepare(reason, AT);
            assert_eq!(core.prepared(1, Asking), Some(Work::Wait(1)));
            assert_eq!(core.prepared(1, Asking), None, "said twice");
            assert_eq!(core.unanswered(1, false), None);
            assert_eq!(core.status.state, Preparing, "the short limit is off");
            let work = match answer {
                Some(answer) => core.prepared(1, answer),
                None => core.unanswered(1, true),
            };
            assert_eq!((core.status.state, code(&core.status)), expected);
            // With something unsaved the app never ends, also not when nobody answers at all.
            assert_ne!(work, Some(Work::End));
            assert_eq!(work.is_some(), answer == Some(Ready));
        }
    }
    // Nobody is there to be asked.
    let mut core = core("scheduled");
    core.prepare(PrepareReason::Tray, AT);
    assert_eq!(core.prepared(1, Asking), None);
    assert_eq!(
        (core.status.state, code(&core.status)),
        (Scheduled, Some(UpdateError::Unsaved))
    );
}

/// The wish to quit is kept until it is fulfilled or taken back by an unsaved form.
#[test]
fn quitting_installs_what_waits_and_ends_the_app() {
    for name in STATES {
        let mut core = core(name);
        let state = core.status.state;
        let work = core.quit(AT);
        match state {
            Ready | Scheduled => {
                let Some(Work::Prepare(question)) = work else {
                    panic!("{name}")
                };
                assert_eq!(question.reason, PrepareReason::Quit);
            }
            // The question that is already open decides, now for quitting.
            Preparing => {
                assert_eq!(work, None);
                let ready = core.prepared(1, PreparedResult::Ready);
                assert!(matches!(ready, Some(Work::Install(_, Occasion::Quit))));
            }
            _ => assert_eq!(work, Some(Work::End), "{name}"),
        }
    }
    // A page that says nothing must not hold the app.
    let mut core = core("ready");
    core.quit(AT);
    assert_eq!(core.unanswered(1, false), Some(Work::End));
    // Neither must an installation that does not take place.
    for error in [Busy, Backup, Installer, Blocked, Verification, Offline] {
        let mut core = super::contract::core("ready");
        core.quit(AT);
        core.prepared(1, PreparedResult::Ready);
        assert_eq!(
            core.install_failed(core.run, error, AT),
            Some(Work::End),
            "{error:?}"
        );
        let mut core = super::contract::core("ready");
        core.restart(AT);
        core.prepared(1, PreparedResult::Ready);
        assert_eq!(core.install_failed(core.run, error, AT), None, "{error:?}");
        assert_eq!(code(&core.status), Some(error));
        let problem = core.status.error.expect("problem");
        assert_eq!(
            (problem.during, problem.by_hand),
            (UpdateStep::Installation, true)
        );
    }
    // Quit while an installation from the tray is being prepared: a question of its own.
    let mut core = super::contract::core("ready");
    core.rest_in_tray(AT);
    assert!(
        matches!(core.quit(AT), Some(Work::Prepare(question)) if question.reason == PrepareReason::Quit)
    );
}

#[test]
fn update_now_takes_over_a_quiet_security_download() {
    let mut core = core("security");
    core.record.automatic = true;
    core.show_record();
    let Some(Work::Download(_)) = core.tick(AT, &never) else {
        panic!("no download");
    };
    let run = core.run;
    assert!(core.status.quiet);
    assert_eq!(core.restart(AT), None, "the download goes on");
    assert!(!core.status.quiet && core.status.then_restart && core.run == run);
    assert!(matches!(core.downloaded(run, AT), Some(Work::Prepare(_))));
}

#[test]
fn a_problem_says_what_failed_and_who_had_asked() {
    let of = |core: &Core| {
        let problem = core.status.error.clone().expect("problem");
        (problem.during, problem.by_hand)
    };
    assert_eq!(of(&core("server")), (UpdateStep::Check, true));
    assert_eq!(of(&core("download")), (UpdateStep::Download, false));
    let mut asked = core("metered");
    asked.download();
    asked.download_failed(asked.run, UpdateProblem::new(Download), AT);
    assert_eq!(of(&asked), (UpdateStep::Download, true));
    let mut silent = core("idle");
    silent.tick(AT + 2 * DAY, &never);
    silent.missed(silent.run, Clock, AT);
    assert_eq!(of(&silent), (UpdateStep::Check, false));
}
