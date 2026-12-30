// SPDX-License-Identifier: AGPL-3.0-only
//! Written by the review of step 1 (`docs/reviews/2026-12-30-updates-step1.md`). Each test showed a defect found
//! there, repaired since.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::*;
use tabula_update_server::envelope as envelope_of;

/// A quiet download that ended because the network was gone. Nothing listens on that port.
fn lost_the_network() -> Bench {
    let bench = Bench::new();
    let mut release = bench.release();
    release.text["platforms"][TARGET]["url"] = json!("http://127.0.0.1:1/file");
    bench.publish(&release);
    let status = bench.tick();
    assert_eq!(code(&status), Some(UpdateError::Offline), "{status:?}");
    bench
}

/// The states told since the last call.
fn told_since(bench: &Bench) -> Vec<UpdateState> {
    let told = std::mem::take(&mut *lock(&bench.told));
    told.iter().map(|status| status.state).collect()
}

#[test]
fn no_retry_by_itself_after_automatic_was_switched_off() {
    let bench = lost_the_network();
    bench.set((false, true, Channel::Stable));
    told_since(&bench);
    bench.pass(6 * 60_000);
    bench.tick();
    assert!(!told_since(&bench).contains(&UpdateState::Downloading));
}

#[test]
fn no_retry_by_itself_on_a_metered_connection() {
    let bench = lost_the_network();
    bench.system.is_metered.store(true, Ordering::Relaxed);
    told_since(&bench);
    bench.pass(6 * 60_000);
    bench.tick();
    assert!(!told_since(&bench).contains(&UpdateState::Downloading));
}

#[test]
fn no_check_by_itself_after_the_daily_check_was_switched_off() {
    let bench = Bench::new();
    lock(&bench.updates.0.core).check();
    let run = lock(&bench.updates.0.core).run;
    lock(&bench.updates.0.core).missed(run, UpdateError::Offline, NOW * 1000);
    bench.set((false, false, Channel::Stable));
    bench.pass(6 * 60_000);
    bench.tick();
    assert_eq!(bench.server.requests().len(), 0);
}

#[test]
fn a_waiting_version_stays_ready_when_a_newer_one_cannot_be_fetched() {
    let bench = Bench::new();
    bench.publish(&bench.release());
    assert_eq!(bench.tick().state, UpdateState::Ready);
    let mut newer = bench.release_of("0.6.0", NOW - 1800);
    newer.text["platforms"][TARGET]["url"] = json!("http://127.0.0.1:1/file");
    bench.publish(&newer);
    bench.pass(2 * DAY);
    let status = bench.tick();
    assert_eq!(status.state, UpdateState::Ready, "{status:?}");
}

#[test]
fn one_key_with_two_comments_has_not_two_roles() {
    let (key, spare) = (Key::new().public(), Key::new().public());
    let text = String::from_utf8(STANDARD.decode(&key).expect("base64")).expect("text");
    let (_, body) = text.split_once('\n').expect("two lines");
    let same = STANDARD.encode(format!("untrusted comment: another\n{body}"));
    assert!(Keys::new(&[&key], &[&same], &spare).is_none());
}

#[test]
fn a_key_cut_short_means_no_keys() {
    let (key, other, spare) = (
        Key::new().public(),
        Key::new().public(),
        Key::new().public(),
    );
    let text = String::from_utf8(STANDARD.decode(&key).expect("base64")).expect("text");
    let line = text.lines().nth(1).expect("two lines");
    let bytes = STANDARD.decode(line).expect("base64");
    let of_line = |line: &str| STANDARD.encode(format!("untrusted comment: cut\n{line}"));
    let of_bytes = |bytes: &[u8]| of_line(&STANDARD.encode(bytes));
    assert!(
        Keys::new(&[&of_bytes(&bytes)], &[&other], &spare).is_some(),
        "the helper is right"
    );

    let mut bad = vec![
        String::new(),
        " \n".to_owned(),
        "no base64 !".to_owned(),
        // A key without the outer base64, and without the comment line.
        text.clone(),
        STANDARD.encode(line),
        STANDARD.encode([0xff, 0xfe, b'\n', 0xff]),
        STANDARD.encode("\n"),
        of_line("RWQf"),
        of_line("no base64 !"),
        of_line(&line[..line.len() - 1]),
        of_bytes(&[&bytes[..], &[0]].concat()),
        // Another kind of key.
        of_bytes(&[b"XX", &bytes[2..]].concat()),
    ];
    bad.extend((0..bytes.len()).map(|length| of_bytes(&bytes[..length])));
    bad.extend((0..key.len()).map(|length| key[..length].to_owned()));
    for bad in &bad {
        assert!(Keys::new(&[bad], &[&other], &spare).is_none(), "{bad:?}");
        assert!(Keys::new(&[&other], &[bad], &spare).is_none(), "{bad:?}");
        assert!(Keys::new(&[&other], &[&spare], bad).is_none(), "{bad:?}");
    }
}

/// Neither do a manifest and a signature that were cut short anywhere, nor numbers at their limits.
#[test]
fn malformed_input_from_outside_is_refused_without_a_panic() {
    let bench = Bench::new();
    let (keys, record) = (bench.keys().expect("keys"), Record::default());
    let signature = bench.main.sign(b"x", Some("0.5.0"));
    let inner = String::from_utf8(STANDARD.decode(&signature).expect("base64")).expect("text");
    assert!(keys.for_program(&signature).is_some());
    for length in 0..inner.trim_end().len() - 1 {
        assert!(keys.for_program(&signature[..length]).is_none());
        // A shorter free text of the signature is no fault of its form, so only: no panic.
        let _ = keys.for_program(&STANDARD.encode(&inner[..length]));
    }

    let envelope = String::from_utf8(bench.release().signed(&bench.manifest)).expect("text");
    assert!(Manifest::open(&envelope, &keys, &record).is_some());
    for length in 0..envelope.len() {
        if let Some(cut) = envelope.get(..length) {
            assert!(Manifest::open(cut, &keys, &record).is_none());
        }
    }
    let deep = "[".repeat(100_000);
    let signed = bench.manifest.sign(deep.as_bytes(), None);
    let deep = String::from_utf8(envelope_of(&deep, &signed)).expect("text");
    assert!(Manifest::open(&deep, &keys, &record).is_none());

    // Signed, so only our own mistake; still no reason to fall over.
    for (name, value) in [
        ("sequence", json!(i64::MIN)),
        ("sequence", json!(i64::MAX)),
        ("bytes", json!({ TARGET: u64::MAX })),
        ("bytes", json!({ TARGET: 0 })),
        ("databaseSchema", json!(u32::MAX)),
        ("rollout", json!(255)),
    ] {
        let bench = Bench::new();
        bench.publish(&bench.release().with(name, value));
        bench.check();
    }
}

/// A record that anybody may have written.
#[test]
fn numbers_at_their_limits_in_the_record_do_no_harm() {
    let version = Version::new(0, 5, 0);
    for (time, count) in [(i64::MIN, u32::MAX), (i64::MAX, u32::MAX), (0, 0)] {
        let mut bench = Bench::new();
        let mut record = Record {
            last_success: Some(time),
            last_empty: Some(time),
            ..Record::default()
        };
        record.held.insert(version.clone(), time);
        record.failures.insert(version.clone(), count);
        record.remember(Channel::Beta, "key", time);
        record
            .save(&bench.directory.path().join("updates"))
            .expect("saved");
        bench.start_again();
        bench.publish(&bench.release());
        bench.tick();
        bench.check();
        bench.set((true, true, Channel::Beta));
    }
}
