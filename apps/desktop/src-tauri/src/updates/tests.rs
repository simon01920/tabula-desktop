// SPDX-License-Identifier: AGPL-3.0-only
//! UPDATES §8, tests 1 to 8 and the contract part of 17, against the server of `tools/update-server`. The keys are made
//! anew by each test and live in memory. "Installing" is a note in a list: nothing is ever started.

use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64};

use serde_json::json;
use tabula_update_server::{Answer, Key, Release, Server, envelope};
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri_plugin_updater::{UpdaterBuilder, UpdaterExt};

use super::core::DAY;
use super::*;

mod contract;
mod install;
mod review;
mod review3;

/// In seconds: 2027-01-15.
const NOW: i64 = 1_800_000_000;
const MANIFEST: &str = "/latest-stable.json";
const RESERVE: &str = "/reserve/latest-stable.json";
const BETA: &str = "/latest-beta.json";
const FILE: &str = "/file";
const BYTES: usize = 40_000;

struct Fixed {
    app: AppHandle<MockRuntime>,
    now: AtomicI64,
    is_metered: AtomicBool,
    is_writable: AtomicBool,
    is_administrator: AtomicBool,
    free: AtomicU64,
    installed: Mutex<Vec<(String, usize)>>,
    /// What an installation did, in order.
    steps: Mutex<Vec<String>>,
    limits: Limits,
    backup: Mutex<Result<(), UpdateError>>,
    guard: Mutex<Result<(), UpdateError>>,
    place: Mutex<Option<Place>>,
    is_resting: AtomicBool,
    /// Happens during the backup.
    meanwhile: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    /// What the installer answers.
    installer: Mutex<Result<(), UpdateError>>,
}

struct OfTest(Arc<Fixed>);

impl System for OfTest {
    fn now(&self) -> i64 {
        self.0.now.load(Ordering::Relaxed)
    }
    fn is_metered(&self) -> bool {
        self.0.is_metered.load(Ordering::Relaxed)
    }
    fn free_space(&self, _: &Path) -> io::Result<u64> {
        Ok(self.0.free.load(Ordering::Relaxed))
    }
    fn is_writable(&self) -> bool {
        self.0.is_writable.load(Ordering::Relaxed)
    }
    fn is_administrator(&self) -> bool {
        self.0.is_administrator.load(Ordering::Relaxed)
    }
    fn languages(&self) -> Vec<String> {
        vec!["sk-SK".to_owned(), "sk".to_owned()]
    }
    fn updater(&self) -> UpdaterBuilder {
        // On macOS the plugin wants a program inside a bundle.
        self.0
            .app
            .updater_builder()
            .executable_path("Test.app/Contents/MacOS/test")
    }
    fn back_up(&self) -> Result<(), UpdateError> {
        self.0.note("back up");
        if let Some(meanwhile) = lock(&self.0.meanwhile).take() {
            meanwhile();
        }
        *lock(&self.0.backup)
    }
    fn place(&self) -> Option<Place> {
        lock(&self.0.place).clone()
    }
    fn start_guard(&self, directory: &Path) -> Result<(), UpdateError> {
        assert!(directory.ends_with("updates"));
        self.0.note("guard");
        *lock(&self.0.guard)
    }
    fn close(&self) {
        self.0.note("close");
    }
    fn reopen(&self) {
        self.0.note("reopen");
    }
    fn run_installer(&self, update: &Update, bytes: &[u8]) -> Result<(), UpdateError> {
        update.verify(bytes).expect("only verified files get here");
        assert_eq!(
            update.target, TARGET,
            "the entry that was checked, not one the plugin prefers"
        );
        self.0.note("installer");
        lock(&self.0.installed).push((update.version.clone(), bytes.len()));
        *lock(&self.0.installer)
    }
    fn leave(&self, occasion: Occasion) {
        self.0.note(&format!("leave {occasion:?}"));
    }
    fn is_resting(&self, resting: Duration) -> bool {
        assert_eq!(resting, RESTING);
        self.0.is_resting.load(Ordering::Relaxed)
    }
}

const RESTING: Duration = Duration::from_secs(1800);

impl Fixed {
    fn note(&self, step: &str) {
        lock(&self.steps).push(step.to_owned());
    }

    fn steps(&self) -> Vec<String> {
        std::mem::take(&mut *lock(&self.steps))
    }
}

/// A computer with Tabula 0.4.0 and a server.
struct Bench {
    server: Server,
    main: Key,
    manifest: Key,
    spare: Key,
    system: Arc<Fixed>,
    directory: tempfile::TempDir,
    told: Arc<Mutex<Vec<UpdateStatus>>>,
    asked: Arc<Mutex<Vec<UpdatePrepare>>>,
    updates: Updates,
}

fn file(fill: u8) -> Vec<u8> {
    let start: &[u8] = if cfg!(target_os = "macos") {
        &[0x1f, 0x8b]
    } else {
        b"MZ"
    };
    let mut bytes = start.to_vec();
    bytes.resize(BYTES, fill);
    bytes
}

fn system(version: &str, limits: Limits) -> Arc<Fixed> {
    let mut context = mock_context(noop_assets());
    context.package_info_mut().version = version.parse().expect("version");
    // As in `tauri.release.conf.json`; the key is given anew for every file.
    context.config_mut().plugins.0.insert(
        "updater".to_owned(),
        json!({ "pubkey": "", "requireSignedVersion": true, "windows": { "installMode": "basicUi" } }),
    );
    let builder = mock_builder().plugin(tauri_plugin_updater::Builder::new().build());
    Arc::new(Fixed {
        app: builder
            .build(context)
            .expect("app without a window")
            .handle()
            .clone(),
        now: AtomicI64::new(NOW * 1000),
        is_metered: AtomicBool::new(false),
        is_writable: AtomicBool::new(true),
        is_administrator: AtomicBool::new(false),
        free: AtomicU64::new(1 << 40),
        installed: Mutex::new(Vec::new()),
        steps: Mutex::default(),
        limits,
        backup: Mutex::new(Ok(())),
        guard: Mutex::new(Ok(())),
        place: Mutex::default(),
        is_resting: AtomicBool::new(false),
        meanwhile: Mutex::default(),
        installer: Mutex::new(Ok(())),
    })
}

/// For everything that is to end by itself: a busy computer must not look like a silent server. Windows needs 2 s to refuse
/// a port, which is "offline".
const PATIENT: Limits = Limits {
    connect: Duration::from_secs(30),
    manifest: Duration::from_secs(30),
    last_look: Duration::from_secs(30),
    attempt: Duration::from_secs(30),
    // 0.8 s for the file of the tests.
    slowest: 50_000,
    pause: Duration::from_millis(5),
};
/// Only for a server that never answers: what is to fail is then ended by the limit.
const SHORT: Limits = Limits {
    manifest: Duration::from_secs(3),
    attempt: Duration::from_secs(1),
    ..PATIENT
};

fn setup(server: &Server, system: &Arc<Fixed>, directory: &Path, keys: Option<Keys>) -> Setup {
    Setup {
        system: Box::new(OfTest(system.clone())),
        keys,
        stable: vec![server.url(MANIFEST), server.url(RESERVE)],
        beta: vec![server.url(BETA)],
        directory: directory.join("updates"),
        current: system.app.package_info().version.clone(),
        schema: 3,
        profile: directory.join("profile"),
        built_at: NOW - 30 * 86_400,
        transport: Transport {
            limits: system.limits,
            is_local: true,
        },
        tick: Duration::from_secs(60),
        resting: RESTING,
    }
}

fn updates(
    server: &Server,
    system: &Arc<Fixed>,
    directory: &Path,
    keys: Option<Keys>,
    told: &Arc<Mutex<Vec<UpdateStatus>>>,
    asked: &Arc<Mutex<Vec<UpdatePrepare>>>,
) -> Updates {
    let (told, asked, noted) = (told.clone(), asked.clone(), system.clone());
    let tell: Tell = Box::new(move |out| match out {
        Out::Changed(status) => lock(&told).push(status.clone()),
        Out::Prepare(question) => {
            let mut asked = lock(&asked);
            if asked.last() != Some(question) {
                asked.push(question.clone());
            }
        }
        Out::Open(address) => panic!("a test opens {address}"),
        Out::Show => noted.note("show"),
        Out::End => noted.note("end"),
    });
    Updates::real(setup(server, system, directory, keys), tell, None)
}

impl Bench {
    fn new() -> Self {
        Self::with(PATIENT)
    }

    fn with(limits: Limits) -> Self {
        let (server, system) = (Server::start(), system("0.4.0", limits));
        let (main, manifest, spare) = (Key::new(), Key::new(), Key::new());
        let directory = tempfile::tempdir().expect("directory");
        let (told, asked) = (Arc::default(), Arc::default());
        let keys = Keys::new(&[&main.public()], &[&manifest.public()], &spare.public());
        assert!(keys.is_some());
        let updates = updates(&server, &system, directory.path(), keys, &told, &asked);
        server.set(FILE, Answer::File(file(7)));
        Bench {
            server,
            main,
            manifest,
            spare,
            system,
            directory,
            told,
            asked,
            updates,
        }
    }

    fn keys(&self) -> Option<Keys> {
        let (main, manifest) = (self.main.public(), self.manifest.public());
        Keys::new(&[&main], &[&manifest], &self.spare.public())
    }

    /// The program was closed and started again.
    fn start_again(&mut self) {
        self.updates.step(|core, _| {
            core.run += 1;
            None
        });
        let directory = self.directory.path();
        self.updates = updates(
            &self.server,
            &self.system,
            directory,
            self.keys(),
            &self.told,
            &self.asked,
        );
    }

    /// 0.5.0, signed an hour ago with the main key.
    fn release(&self) -> Release {
        self.release_of("0.5.0", NOW - 3600)
    }

    fn release_of(&self, version: &str, sequence: i64) -> Release {
        Release::new(
            version,
            sequence,
            &self.server.url(FILE),
            &file(7),
            &self.main,
        )
    }

    fn publish(&self, release: &Release) {
        self.server
            .set(MANIFEST, Answer::File(release.signed(&self.manifest)));
    }

    /// Looks by hand and waits until everything has come to rest.
    fn check(&self) -> UpdateStatus {
        self.updates.check();
        self.settled()
    }

    fn tick(&self) -> UpdateStatus {
        self.updates.tick();
        self.settled()
    }

    fn settled(&self) -> UpdateStatus {
        use UpdateState::*;
        for _ in 0..60_000 {
            let status = self.updates.status();
            let is_looking = lock(&self.updates.0.core).is_looking();
            if !is_looking && !matches!(status.state, Checking | Downloading) {
                return status;
            }
            thread::sleep(Duration::from_millis(1));
        }
        panic!("still {:?}", self.updates.status());
    }

    fn pass(&self, milliseconds: i64) {
        self.system.now.fetch_add(milliseconds, Ordering::Relaxed);
    }

    fn set(&self, options: (bool, bool, Channel)) -> UpdateStatus {
        let (automatic, daily_check, channel) = options;
        self.updates.set_options(&UpdateOptions {
            automatic,
            daily_check,
            channel,
        });
        self.settled()
    }

    fn record(&self) -> Record {
        lock(&self.updates.0.core).record.clone()
    }

    /// The names in the folder.
    fn files(&self) -> Vec<String> {
        let entries = fs::read_dir(self.directory.path().join("updates"))
            .into_iter()
            .flatten();
        let names = entries.map(|entry| entry.expect("entry").file_name());
        let names = names.map(|name| name.to_string_lossy().into_owned());
        names.filter(|name| name != "state.json").collect()
    }

    fn installed(&self) -> Vec<(String, usize)> {
        lock(&self.system.installed).clone()
    }

    /// "Restart to update", answered with "ready".
    fn restart(&self) -> UpdateStatus {
        assert_eq!(self.updates.restart().state, UpdateState::Preparing);
        let token = lock(&self.asked).last().expect("a question").token;
        self.updates.prepared(token, PreparedResult::Ready);
        for _ in 0..12_000 {
            let status = self.updates.status();
            if status.state != UpdateState::Preparing || !self.installed().is_empty() {
                return status;
            }
            thread::sleep(Duration::from_millis(5));
        }
        panic!("the installation never began");
    }
}

fn code(status: &UpdateStatus) -> Option<UpdateError> {
    status.error.as_ref().map(|error| error.code)
}

fn offered(status: &UpdateStatus) -> Option<&str> {
    status.offer.as_ref().map(|offer| offer.version.as_str())
}

/// Test 1.
#[test]
fn a_newer_version_with_right_signatures_becomes_ready_and_survives_a_restart() {
    let mut bench = Bench::new();
    bench.publish(&bench.release());
    let status = bench.tick();
    assert_eq!(status.state, UpdateState::Ready, "{status:?}");
    let offer = status.offer.clone().expect("offer");
    assert_eq!(
        (offer.version.as_str(), offer.bytes),
        ("0.5.0", BYTES as i64)
    );
    assert_eq!(
        (offer.lines, offer.lines_language),
        (vec!["Rýchlejšie hľadanie".to_owned()], "sk".to_owned())
    );
    assert_eq!(offer.published_at, 1_801_472_400_000);
    assert!(!offer.security && status.error.is_none() && status.progress.is_none());
    assert_eq!(status.last_checked_at, Some(NOW * 1000));
    assert_eq!(status.newest_manifest_at, Some((NOW - 3600) * 1000));

    // It went through these states, the download was quiet, and every change has a higher number.
    // The state can be read a moment before it is told.
    for _ in 0..12_000 {
        if lock(&bench.told).last().map(|told| told.revision) == Some(status.revision) {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    let told = lock(&bench.told).clone();
    let mut states: Vec<_> = told.iter().map(|status| status.state).collect();
    states.dedup();
    assert_eq!(
        states,
        [
            UpdateState::Checking,
            UpdateState::Downloading,
            UpdateState::Ready
        ]
    );
    let mut downloading = told
        .iter()
        .filter(|status| status.state == UpdateState::Downloading);
    assert!(downloading.all(|status| status.quiet));
    let last = told
        .iter()
        .rev()
        .find_map(|status| status.progress.clone())
        .expect("progress");
    assert_eq!((last.done, last.total), (BYTES as i64, BYTES as i64));
    assert!(told.is_sorted_by(|a, b| a.revision < b.revision));

    let name = &bench.files()[0];
    assert_eq!(bench.files().len(), 1);
    let kept = fs::read(bench.directory.path().join("updates").join(name)).expect("file");
    assert_eq!(kept, file(7));

    // The check tells the host nothing about this computer.
    let requests = bench.server.requests();
    assert_eq!(requests.len(), 2);
    assert!(requests[0].starts_with("GET /latest-stable.json HTTP/1.1"));
    assert!(
        !requests[0].contains("0.4.0") && !requests[0].contains('?'),
        "{}",
        requests[0]
    );

    bench.updates.later();
    bench.start_again();
    let again = bench.updates.status();
    assert_eq!(again.state, UpdateState::Scheduled);
    assert_eq!(again.offer, status.offer);
    assert_eq!(bench.server.requests().len(), 2, "nothing is fetched twice");
    let status = bench.restart();
    assert_eq!(status.state, UpdateState::Preparing);
    assert_eq!(bench.installed(), [("0.5.0".to_owned(), BYTES)]);
}

/// Test 2.
#[test]
fn a_changed_file_a_strange_key_and_an_empty_signature_are_refused() {
    let entry = |release: &mut Release, signature: &str| {
        release.text["platforms"][TARGET]["signature"] = json!(signature);
    };
    type Attack = fn(&Bench, &mut Release, fn(&mut Release, &str));
    let attacks: [Attack; 5] = [
        |bench, _, _| bench.server.set(FILE, Answer::File(file(8))),
        |_, release, entry| entry(release, &Key::new().sign(&file(7), Some("0.5.0"))),
        |_, release, entry| entry(release, ""),
        // Right key, but it does not say for which version.
        |bench, release, entry| entry(release, &bench.main.sign(&file(7), None)),
        // Signed, but no installer of this system: the reach of the spare key, which also signs manifests.
        |bench, release, entry| {
            let text = vec![b'{'; BYTES];
            entry(release, &bench.spare.sign(&text, Some("0.5.0")));
            bench.server.set(FILE, Answer::File(text));
        },
    ];
    for (number, attack) in attacks.into_iter().enumerate() {
        let bench = Bench::new();
        let mut release = bench.release();
        attack(&bench, &mut release, entry);
        bench.publish(&release);
        let status = bench.tick();
        assert_eq!(status.state, UpdateState::Failed, "attack {number}");
        assert_eq!(
            code(&status),
            Some(UpdateError::Verification),
            "attack {number}"
        );
        assert_eq!(bench.files(), [""; 0], "attack {number}");
        assert!(
            bench.server.hits(FILE) <= 1,
            "not tried again: attack {number}"
        );

        // Not by itself for seven days, but for a click.
        let hits = bench.server.hits(FILE);
        bench.pass(DAY + HOUR);
        let status = bench.tick();
        assert_eq!(
            (status.state, status.wait_reason),
            (UpdateState::Available, Some(WaitReason::AskFirst))
        );
        assert_eq!(bench.server.hits(FILE), hits);
        bench.pass(7 * DAY);
        assert_eq!(bench.tick().state, UpdateState::Failed);
        bench.server.set(FILE, Answer::File(file(7)));
        bench.publish(&bench.release());
        bench.check();
        bench.updates.download();
        assert_eq!(bench.settled().state, UpdateState::Ready, "attack {number}");
    }
}

/// UPDATES §4.2, "Download on disk swapped": checked again immediately before the installation.
#[test]
fn a_file_swapped_or_taken_from_the_disk_is_never_installed() {
    for (is_taken, expected) in [
        (false, UpdateError::Verification),
        (true, UpdateError::Blocked),
    ] {
        let bench = Bench::new();
        bench.publish(&bench.release());
        assert_eq!(bench.tick().state, UpdateState::Ready);
        let path = bench
            .directory
            .path()
            .join("updates")
            .join(&bench.files()[0]);
        if is_taken {
            fs::remove_file(path).expect("removed");
        } else {
            fs::write(path, file(8)).expect("swapped");
        }
        let status = bench.restart();
        assert_eq!(
            (status.state, code(&status)),
            (UpdateState::Failed, Some(expected))
        );
        assert!(bench.installed().is_empty() && bench.files().is_empty());
    }

    // Noticed at the start too: not fetched again and again.
    let mut bench = Bench::new();
    bench.publish(&bench.release());
    bench.tick();
    let path = bench
        .directory
        .path()
        .join("updates")
        .join(&bench.files()[0]);
    fs::remove_file(path).expect("removed");
    bench.start_again();
    assert_eq!(bench.updates.status().state, UpdateState::Idle);
    bench.pass(DAY + HOUR);
    assert_eq!(bench.tick().state, UpdateState::Available);
    assert_eq!(bench.server.hits(FILE), 1);
}

/// Test 3.
#[test]
fn an_old_file_under_a_new_number_is_refused() {
    let bench = Bench::new();
    let mut release = bench.release_of("0.4.0", NOW - 3600);
    release.text["version"] = json!("0.9.0");
    bench.publish(&release);
    let status = bench.check();
    assert_eq!(
        (status.state, code(&status)),
        (UpdateState::Failed, Some(UpdateError::Verification))
    );
    assert_eq!((offered(&status), bench.files().len()), (Some("0.9.0"), 0));
}

/// Test 4.
#[test]
fn no_older_version_no_older_database_and_no_way_around_https() {
    let bench = Bench::new();
    let elsewhere = bench.server.url(FILE).replace("127.0.0.1", "localhost");
    let mut sequence = NOW - 3600;
    let mut refused = |change: &dyn Fn(Release) -> Release, version: &str| {
        sequence += 1;
        bench.publish(&change(bench.release_of(version, sequence)));
        let status = bench.check();
        assert_eq!(
            (status.state, offered(&status)),
            (UpdateState::Idle, None),
            "{status:?}"
        );
    };
    refused(&|release| release, "0.4.0");
    refused(&|release| release, "0.3.9");
    refused(&|release| release.with("databaseSchema", json!(2)), "0.5.0");
    refused(
        &|release| release.with("withdrawn", json!(["0.5.0"])),
        "0.5.0",
    );
    refused(
        &|release| release.with("bytes", json!({ TARGET: 300_000_000 })),
        "0.5.0",
    );
    let insecure = |mut release: Release| {
        release.text["platforms"][TARGET]["url"] = json!(elsewhere);
        release
    };
    refused(&insecure, "0.5.0");
    assert_eq!(bench.server.hits(FILE), 0);

    // The same rule after a redirect, for the file and for the manifest. `localhost` would lead to the same server.
    let mut release = bench.release_of("0.5.0", NOW - 60);
    release.text["platforms"][TARGET]["url"] = json!(bench.server.url("/moved"));
    bench
        .server
        .set("/moved", Answer::Redirect(elsewhere.clone()));
    bench.publish(&release);
    let status = bench.check();
    assert_eq!(
        (status.state, code(&status)),
        (UpdateState::Failed, Some(UpdateError::Download))
    );
    assert_eq!(
        (bench.server.hits("/moved"), bench.server.hits(FILE)),
        (3, 0)
    );

    let bench = Bench::new();
    let real = bench.server.url("/real");
    bench.server.set(
        "/real",
        Answer::File(bench.release().signed(&bench.manifest)),
    );
    bench.server.set(
        MANIFEST,
        Answer::Redirect(real.replace("127.0.0.1", "localhost")),
    );
    let status = bench.check();
    assert_eq!(
        (status.state, bench.server.hits("/real")),
        (UpdateState::Failed, 0)
    );
    bench.server.set(MANIFEST, Answer::Redirect(real));
    assert_eq!(
        bench.check().state,
        UpdateState::Ready,
        "an allowed redirect is followed"
    );
}

/// Test 4, with the settings of the app: they allow no `http:` at all.
#[test]
fn the_real_client_never_speaks_plain_http() {
    let _ = Bench::new();
    let server = Server::start();
    server.set("/x", Answer::File(b"x".to_vec()));
    let transport = Transport {
        limits: PATIENT,
        is_local: false,
    };
    assert!(!transport.allows(&Url::parse(&server.url("/x")).expect("address")));
    assert!(transport.allows(&Url::parse(site::HOSTS[0]).expect("address")));
    let client = transport.client().expect("client");
    let answer = async_runtime::block_on(client.get(server.url("/x")).send());
    assert!(answer.is_err() && server.requests().is_empty());
    assert!(
        site::addresses("beta")
            .iter()
            .all(|address| address.starts_with("https://"))
    );
}

/// Test 5.
#[test]
fn an_interrupted_download_is_never_ready_and_the_next_try_works() {
    let whole = file(7);
    let bad = [
        Answer::Cut(whole.clone(), BYTES / 100),
        Answer::Cut(whole.clone(), BYTES / 2),
        Answer::Cut(whole.clone(), BYTES * 99 / 100),
        Answer::Stall(whole.clone(), BYTES / 2),
        Answer::Silent,
        Answer::Endless,
        Answer::Status(500),
        // Announces another size than the manifest.
        Answer::File(whole[..BYTES - 1].to_vec()),
        // The same, and all of it is there at once.
        Answer::File(whole[..100].to_vec()),
        // Nobody can compare these two before the end.
        Answer::Unannounced(whole[..BYTES / 2].to_vec()),
        Answer::File(Vec::new()),
    ];
    for (number, answer) in bad.into_iter().enumerate() {
        let bench = Bench::with(match answer {
            Answer::Stall(..) | Answer::Silent => SHORT,
            _ => PATIENT,
        });
        bench.publish(&bench.release());
        bench.server.set(FILE, answer);
        let status = bench.tick();
        assert_eq!(status.state, UpdateState::Failed, "case {number}");
        assert_eq!(code(&status), Some(UpdateError::Download), "case {number}");
        assert_eq!(bench.server.hits(FILE), ATTEMPTS, "case {number}");
        assert_eq!(bench.files(), [""; 0], "case {number}");
        assert!(bench.record().held.is_empty(), "case {number}");
        let told = lock(&bench.told).clone();
        assert!(
            told.iter().all(|status| status.state != UpdateState::Ready),
            "case {number}"
        );

        bench.server.set(FILE, Answer::File(whole.clone()));
        let status = bench.updates.download();
        assert_eq!(
            (status.state, status.quiet),
            (UpdateState::Downloading, false)
        );
        assert_eq!(bench.settled().state, UpdateState::Ready, "case {number}");
    }
}

/// Test 5, continued.
#[test]
fn each_attempt_has_one_time_limit_that_grows_with_the_size() {
    // Works the same where something holds the answer back until it is complete: only the whole time counts.
    let bench = Bench::with(Limits {
        attempt: Duration::from_millis(400),
        slowest: 1_000,
        ..PATIENT
    });
    bench.publish(&bench.release());
    let slow = |pause| Answer::Slow(file(7), BYTES / 6, Duration::from_millis(pause));
    // Seven pieces: longer than the fixed part of the limit, shorter than all of it.
    bench.server.set(FILE, slow(90));
    assert_eq!(bench.tick().state, UpdateState::Ready);
    assert_eq!(bench.server.hits(FILE), 1);

    // Never silent for long, and still too slow.
    let bench = Bench::with(SHORT);
    bench.publish(&bench.release());
    bench.server.set(FILE, slow(400));
    let start = Instant::now();
    let status = bench.tick();
    assert_eq!(code(&status), Some(UpdateError::Download));
    assert_eq!(bench.server.hits(FILE), ATTEMPTS);
    assert!(start.elapsed() >= SHORT.budget(BYTES) * ATTEMPTS as u32);
    assert!(bench.files().is_empty());

    let minutes = |bytes| Limits::NORMAL.budget(bytes).as_secs() / 60;
    assert_eq!((minutes(0), minutes(40 << 20)), (2, 23));
}

/// Test 5, continued.
#[test]
fn one_of_three_attempts_is_enough() {
    let bench = Bench::new();
    bench.publish(&bench.release());
    let cut = Answer::Cut(file(7), BYTES / 2);
    let turns = vec![Answer::File(file(7)), cut.clone(), cut];
    bench.server.set(FILE, Answer::Turns(turns));
    assert_eq!(bench.tick().state, UpdateState::Ready);
    assert_eq!(bench.server.hits(FILE), ATTEMPTS);
}

/// Test 5, continued.
#[test]
fn a_full_disk_and_a_metered_connection_are_said_and_nothing_is_fetched() {
    let bench = Bench::new();
    bench.publish(&bench.release());
    let needed = 3 * BYTES as u64 + SPARE_SPACE;
    bench.system.free.store(needed - 1, Ordering::Relaxed);
    let status = bench.tick();
    let error = status.error.expect("error");
    assert_eq!(
        (status.state, error.code),
        (UpdateState::Failed, UpdateError::DiskSpace)
    );
    assert_eq!(
        (error.needed_bytes, error.free_bytes),
        (Some(needed as i64), Some(needed as i64 - 1))
    );
    assert_eq!(bench.server.hits(FILE), 0);
    bench.system.free.store(needed, Ordering::Relaxed);
    bench.updates.download();
    assert_eq!(bench.settled().state, UpdateState::Ready);

    let bench = Bench::new();
    bench.publish(&bench.release());
    bench.system.is_metered.store(true, Ordering::Relaxed);
    let status = bench.tick();
    assert_eq!(
        (status.state, status.wait_reason),
        (UpdateState::Available, Some(WaitReason::Metered))
    );
    bench.pass(HOUR);
    assert_eq!(bench.tick().state, UpdateState::Available);
    assert_eq!(bench.server.hits(FILE), 0);
    // It is remembered, and fetched by itself when the connection costs nothing any more. Nobody is asked again.
    let mut bench = bench;
    bench.start_again();
    assert_eq!(bench.updates.status().state, UpdateState::Available);
    bench.system.is_metered.store(false, Ordering::Relaxed);
    assert_eq!(bench.tick().state, UpdateState::Ready);
    assert_eq!(bench.server.hits(MANIFEST), 1);

    // A click downloads anyway.
    let bench = Bench::new();
    bench.publish(&bench.release());
    bench.system.is_metered.store(true, Ordering::Relaxed);
    bench.tick();
    bench.updates.download();
    assert_eq!(bench.settled().state, UpdateState::Ready);
}

/// Test 6.
#[test]
fn the_stage_counts_unless_the_student_asks_or_it_is_urgent() {
    for (stage, expected) in [(25, UpdateState::Ready), (26, UpdateState::Idle)] {
        let bench = Bench::new();
        lock(&bench.updates.0.core).record.stage = Some(stage);
        bench.publish(&bench.release().with("rollout", json!(25)));
        assert_eq!(bench.tick().state, expected, "number {stage}");
        assert_eq!(bench.check().state, UpdateState::Ready, "by hand");
    }
    let bench = Bench::new();
    lock(&bench.updates.0.core).record.stage = Some(100);
    let urgent = bench.release().with("rollout", json!(1));
    bench.publish(&urgent.with("securityMinimum", json!("0.4.1")));
    let status = bench.tick();
    assert_eq!(status.state, UpdateState::Ready);
    assert!(status.offer.expect("offer").security);
    let security = status.security.expect("security");
    assert!(security.online_off && security.minimum == "0.4.1");

    let stage = bench.record().stage;
    assert!(stage.is_some_and(|stage| (1..=100).contains(&stage)));
}

/// Test 6, continued.
#[test]
fn a_version_withdrawn_after_the_download_is_deleted_before_installing() {
    // At the daily look, and at the last look before the installation.
    for is_last_look in [false, true] {
        let bench = Bench::new();
        bench.publish(&bench.release());
        assert_eq!(bench.tick().state, UpdateState::Ready);
        let back = bench
            .release_of("0.4.0", NOW)
            .with("withdrawn", json!(["0.5.0"]));
        bench.publish(&back);
        let status = if is_last_look {
            bench.restart()
        } else {
            bench.pass(DAY + HOUR);
            bench.tick()
        };
        assert_eq!((status.state, offered(&status)), (UpdateState::Idle, None));
        assert!(bench.files().is_empty() && bench.installed().is_empty());
    }
}

/// Test 7, roles: 1 main, 2 manifest, 3 spare, 4 unknown.
#[test]
fn each_key_signs_only_what_its_role_allows() {
    let cases = [
        (1, 2, UpdateState::Ready, None),
        (3, 2, UpdateState::Ready, None),
        (2, 2, UpdateState::Failed, Some(UpdateError::Verification)),
        (4, 2, UpdateState::Failed, Some(UpdateError::Verification)),
        (1, 3, UpdateState::Ready, None),
        (1, 1, UpdateState::Failed, Some(UpdateError::Server)),
        (1, 4, UpdateState::Failed, Some(UpdateError::Server)),
    ];
    for (program, manifest, state, error) in cases {
        let bench = Bench::new();
        let unknown = Key::new();
        let key = |number| match number {
            1 => &bench.main,
            2 => &bench.manifest,
            3 => &bench.spare,
            _ => &unknown,
        };
        let url = bench.server.url(FILE);
        let release = Release::new("0.5.0", NOW - 3600, &url, &file(7), key(program));
        bench
            .server
            .set(MANIFEST, Answer::File(release.signed(key(manifest))));
        let status = bench.check();
        assert_eq!(
            (status.state, code(&status)),
            (state, error),
            "program {program}, manifest {manifest}"
        );
        if state == UpdateState::Failed {
            // The wrong role is seen before a byte of the file is fetched.
            assert_eq!(bench.server.hits(FILE), 0);
        }
    }
}

/// Test 7: a build in which two roles share a key, or one is missing, has no keys at all.
#[test]
fn keys_are_complete_and_different_or_none() {
    let [main, manifest, spare, old] = [(); 4].map(|()| Key::new().public());
    assert!(Keys::new(&[&main], &[&manifest], &spare).is_some());
    assert!(Keys::new(&[&main, &old], &[&manifest], &spare).is_some());
    for (mains, manifests, spare) in [
        (vec![""], vec![manifest.as_str()], spare.as_str()),
        (vec![&main], vec![], &spare),
        (vec![], vec![&manifest], &spare),
        (vec![&main], vec![&manifest], ""),
        (vec![&main], vec![&manifest], "not a key"),
        (vec![&main], vec![&main], &spare),
        (vec![&main], vec![&manifest], &main),
        (vec![&main], vec![&manifest], &manifest),
        (vec![&main, &main], vec![&manifest], &spare),
    ] {
        assert!(Keys::new(&mains, &manifests, spare).is_none());
    }
}

/// Test 7, change of keys: a computer that was off meets only the old addresses, over one and over two changes.
#[test]
fn a_late_computer_comes_through_every_change_of_keys() {
    struct Generation {
        main: Key,
        manifest: Key,
        spare: Key,
        address: String,
    }
    let generations: Vec<_> = (0..3)
        .map(|number| Generation {
            main: Key::new(),
            manifest: Key::new(),
            spare: Key::new(),
            address: format!("/latest-stable-{number}.json"),
        })
        .collect();
    let server = Server::start();
    let bytes = file(7);
    server.set(FILE, Answer::File(bytes.clone()));
    let (url, week) = (server.url(FILE), 7 * 86_400);
    let publish = |address: &str, version, sequence, program: &Key, manifest: &Key| {
        let release = Release::new(version, sequence, &url, &bytes, program);
        server.set(address, Answer::File(release.signed(manifest)));
    };
    // The old addresses point to the hand-over releases for ever, the first signed with the spare.
    let [first, second, third] = generations.iter().collect::<Vec<_>>()[..] else {
        unreachable!()
    };
    publish(
        &first.address,
        "0.5.0",
        NOW - 3 * week,
        &first.spare,
        &first.spare,
    );
    publish(
        &second.address,
        "0.6.0",
        NOW - 2 * week,
        &second.main,
        &second.manifest,
    );
    publish(
        &third.address,
        "0.7.0",
        NOW - week,
        &third.main,
        &third.manifest,
    );

    // What each build knows: the hand-over release the old keys too.
    let public = |keys: &[&Key]| keys.iter().map(|key| key.public()).collect::<Vec<_>>();
    let look = |version: &str, known: &[&Generation], address: &str| {
        let main = public(&known.iter().map(|one| &one.main).collect::<Vec<_>>());
        let manifest = public(&known.iter().map(|one| &one.manifest).collect::<Vec<_>>());
        let main: Vec<_> = main.iter().map(String::as_str).collect();
        let manifest: Vec<_> = manifest.iter().map(String::as_str).collect();
        let keys = Keys::new(&main, &manifest, &known[0].spare.public());
        let (system, directory) = (
            system(version, PATIENT),
            tempfile::tempdir().expect("directory"),
        );
        let mut setup = setup(&server, &system, directory.path(), keys);
        setup.stable = vec![server.url(address)];
        setup.built_at = NOW - 60 * 86_400;
        let updates = Updates::real(setup, Box::new(|_| {}), None);
        updates.tick();
        for _ in 0..12_000 {
            let status = updates.status();
            use UpdateState::*;
            if !matches!(status.state, Checking | Downloading) {
                return (status.state, status.offer.map(|offer| offer.version));
            }
            thread::sleep(Duration::from_millis(5));
        }
        panic!("no end");
    };
    let ready = |version: &str| (UpdateState::Ready, Some(version.to_owned()));
    assert_eq!(look("0.4.0", &[first], &first.address), ready("0.5.0"));
    assert_eq!(
        look("0.5.0", &[second, first], &second.address),
        ready("0.6.0")
    );
    assert_eq!(
        look("0.6.0", &[third, second], &third.address),
        ready("0.7.0")
    );
    assert_eq!(
        look("0.7.0", &[third], &third.address),
        (UpdateState::Idle, None)
    );

    // The release after the hand-over knows only the new keys: one signed with an old key is refused.
    publish(&third.address, "0.8.0", NOW, &second.main, &second.manifest);
    assert_eq!(
        look("0.7.0", &[third], &third.address),
        (UpdateState::Idle, None)
    );
    publish(&third.address, "0.8.0", NOW, &second.main, &third.manifest);
    assert_eq!(
        look("0.7.0", &[third], &third.address).0,
        UpdateState::Failed
    );
    // And an app of the first generation believes nothing from the second address.
    assert_eq!(
        look("0.4.0", &[first], &second.address),
        (UpdateState::Idle, None)
    );
}

/// Test 7a.
#[test]
fn a_leaked_manifest_key_cannot_block_the_rescue() {
    let bench = Bench::new();
    let year = 365 * 86_400;
    // Ten years ahead: refused and not remembered.
    bench.publish(&bench.release_of("0.5.0", NOW + 10 * year));
    let status = bench.check();
    assert_eq!(
        (status.state, code(&status)),
        (UpdateState::Failed, Some(UpdateError::Clock))
    );
    assert_eq!(bench.record().newest(Channel::Stable), None);
    // One day ahead: accepted.
    let ahead = bench.release_of("0.5.0", NOW + 86_400);
    bench.publish(&ahead);
    assert_eq!(bench.check().state, UpdateState::Ready);
    assert_eq!(bench.record().newest(Channel::Stable), Some(NOW + 86_400));
    // The spare with a lower number: accepted, and outranks.
    let rescue = bench.release_of("0.6.0", NOW - 60);
    bench
        .server
        .set(MANIFEST, Answer::File(rescue.signed(&bench.spare)));
    bench.pass(DAY + HOUR);
    let status = bench.tick();
    assert_eq!(
        (status.state, offered(&status)),
        (UpdateState::Ready, Some("0.6.0"))
    );
    assert_eq!(status.newest_manifest_at, Some((NOW - 60) * 1000));
    assert_eq!(bench.files().len(), 1, "only one version is kept");
    // The thief again, with a higher number and a higher version, also after a restart.
    let mut bench = bench;
    bench.publish(&bench.release_of("0.7.0", NOW + 2 * 86_400));
    for _ in 0..2 {
        bench.pass(DAY + HOUR);
        assert_eq!(offered(&bench.tick()), Some("0.6.0"));
        bench.start_again();
    }
    // Nor for the other channel.
    let release = bench
        .release_of("0.7.0", NOW + 86_400)
        .with("channel", json!("beta"));
    bench
        .server
        .set(BETA, Answer::File(release.signed(&bench.manifest)));
    assert_eq!(
        offered(&bench.set((true, true, Channel::Beta))),
        Some("0.6.0")
    );

    // A computer whose clock is two years behind: no update, and it says why, also after a silent check.
    let bench = Bench::new();
    bench.pass(-2 * year * 1000);
    bench.publish(&bench.release());
    let status = bench.tick();
    assert_eq!(
        (status.state, code(&status)),
        (UpdateState::Idle, Some(UpdateError::Clock))
    );
    assert_eq!(bench.record().newest(Channel::Stable), None);
    bench.pass(2 * year * 1000);
    let status = bench.check();
    assert_eq!((status.state, code(&status)), (UpdateState::Ready, None));
}

/// Test 8.
#[test]
fn a_manifest_that_is_not_ours_not_for_us_or_old_is_refused_and_the_reserve_asked() {
    type Attack = fn(&Bench) -> Answer;
    let attacks: [Attack; 11] = [
        // Unsigned.
        |bench| Answer::File(envelope(&bench.release().text.to_string(), "")),
        // Changed after it was signed.
        |bench| {
            let text = bench.release().text.to_string();
            let signature = bench.manifest.sign(text.as_bytes(), None);
            Answer::File(envelope(&text.replace("0.5.0", "0.9.9"), &signature))
        },
        |bench| Answer::File(bench.release().signed(&Key::new())),
        // Of the other channel, with a signature that is right.
        |bench| {
            let beta = bench
                .release_of("0.9.9", NOW)
                .with("channel", json!("beta"));
            Answer::File(beta.signed(&bench.manifest))
        },
        // Another kind of signed text.
        |bench| {
            let other = bench
                .release_of("0.9.9", NOW)
                .with("kind", json!("tabula.other"));
            Answer::File(other.signed(&bench.manifest))
        },
        // A genuine old one, from before the last one seen, which offers a build that was withdrawn since.
        |bench| {
            Answer::File(
                bench
                    .release_of("0.4.9", NOW - 90_000)
                    .signed(&bench.manifest),
            )
        },
        |_| Answer::File(vec![b'x'; 5 * 1024 * 1024]),
        |_| Answer::File(b"<!doctype html><title>Welcome</title>".to_vec()),
        |_| Answer::Status(404),
        |_| Answer::Silent,
        |_| Answer::Endless,
    ];
    for (number, attack) in attacks.into_iter().enumerate() {
        // Number 9 is silent.
        let bench = Bench::with(if number == 9 { SHORT } else { PATIENT });
        // Seen first: the present version is the newest, 0.4.9 is withdrawn.
        let seen = bench
            .release_of("0.4.0", NOW - 80_000)
            .with("withdrawn", json!(["0.4.9"]));
        bench.publish(&seen);
        assert_eq!(bench.tick().state, UpdateState::Idle);
        bench.server.set(MANIFEST, attack(&bench));

        // By hand it says so, by itself it is silent. Both ask the second address.
        let status = bench.check();
        assert_eq!(
            (status.state, code(&status)),
            (UpdateState::Failed, Some(UpdateError::Server)),
            "{number}"
        );
        assert_eq!(
            (status.offer, bench.server.hits(RESERVE)),
            (None, 1),
            "attack {number}"
        );
        assert_eq!(status.last_checked_at, Some(NOW * 1000));

        let good = bench.release_of("0.5.0", NOW - 3600);
        bench
            .server
            .set(RESERVE, Answer::File(good.signed(&bench.manifest)));
        assert_eq!(offered(&bench.check()), Some("0.5.0"), "attack {number}");
    }
}

/// Test 8, continued.
#[test]
fn hostile_notes_are_plain_text_and_a_missing_platform_is_nothing_new() {
    let bench = Bench::new();
    let mut lines = vec![
        "<img src=x onerror=alert(1)>\u{202e}\n\u{7}".to_owned(),
        "y".repeat(5_000),
    ];
    lines.extend((0..50).map(|number| number.to_string()));
    bench.publish(&bench.release().with("notes", json!({ "en": lines })));
    let offer = bench.check().offer.expect("offer");
    assert_eq!(offer.lines_language, "en", "there is no Slovak text");
    assert_eq!((offer.lines.len(), offer.lines[1].len()), (10, 200));
    // As written, for an interface that shows text; nothing invisible is left in it.
    assert_eq!(offer.lines[0], "<img src=x onerror=alert(1)>");

    let bench = Bench::new();
    let mut release = bench.release();
    let platforms = release.text["platforms"]
        .as_object_mut()
        .expect("platforms");
    let entry = platforms.remove(TARGET).expect("ours");
    // The plugin would take this name before ours.
    platforms.insert(format!("{TARGET}-nsis"), entry.clone());
    bench.publish(&release);
    let status = bench.check();
    assert_eq!((status.state, code(&status)), (UpdateState::Idle, None));

    // With both, ours is taken: the one whose size and address were checked.
    let mut release = bench.release_of("0.5.0", NOW - 60);
    let mut other = entry;
    other["url"] = json!(bench.server.url("/other"));
    release.text["platforms"][format!("{TARGET}-nsis")] = other;
    bench.publish(&release);
    assert_eq!(bench.check().state, UpdateState::Ready);
    assert_eq!(bench.server.hits("/other"), 0);
}

/// A manifest from before this build is never news, also on a computer that has seen none (UPDATES §5.6).
#[test]
fn a_manifest_older_than_the_build_is_nothing_new() {
    let bench = Bench::new();
    let old = bench.release_of("0.5.0", NOW - 31 * 86_400);
    bench.publish(
        &old.with("securityMinimum", json!("0.5.0"))
            .with("manualOnly", json!(true)),
    );
    let status = bench.check();
    assert_eq!((status.state, offered(&status)), (UpdateState::Idle, None));
    assert!(status.error.is_none() && status.security.is_none() && status.manual_reason.is_none());
}

/// A build without public keys, whatever the server holds.
#[test]
fn a_build_without_keys_never_looks() {
    let bench = Bench::new();
    bench.publish(&bench.release());
    let directory = tempfile::tempdir().expect("directory");
    let (told, asked) = (Arc::default(), Arc::default());
    let updates = updates(
        &bench.server,
        &bench.system,
        directory.path(),
        None,
        &told,
        &asked,
    );
    updates.start();
    for _ in 0..3 {
        bench.pass(2 * DAY);
        updates.tick();
        for status in [
            updates.check(),
            updates.download(),
            updates.later(),
            updates.restart(),
        ] {
            assert_eq!((status.state, status.revision), (UpdateState::Disabled, 0));
        }
    }
    updates.set_options(&UpdateOptions {
        automatic: true,
        daily_check: true,
        channel: Channel::Beta,
    });
    assert!(bench.server.requests().is_empty());
    assert_eq!(
        fs::read_dir(directory.path()).expect("directory").count(),
        0,
        "it writes nothing"
    );

    // The app of today is such a build, and a development build stays one.
    let app = &bench.system.app;
    let opened = open(
        app,
        directory.path(),
        directory.path(),
        &Dev::default(),
        Begun::default(),
        Hands {
            show: |_| {},
            tray: |_, _| {},
            end: |_| {},
        },
    );
    assert!(matches!(opened.0.kind, Kind::Off));
    assert_eq!(opened.status().state, UpdateState::Disabled);
}

/// UPDATES §5.1.
#[test]
fn it_looks_once_a_day_and_less_often_after_failures() {
    let mut bench = Bench::new();
    bench.publish(&bench.release_of("0.4.0", NOW));
    let hits = |bench: &Bench| bench.server.hits(MANIFEST);
    bench.tick();
    for _ in 0..23 {
        bench.pass(HOUR);
        bench.tick();
    }
    bench.start_again();
    bench.tick();
    assert_eq!(hits(&bench), 1, "not at other starts");
    // Up to an hour is added, so that not everybody asks at the same time.
    bench.pass(2 * HOUR);
    bench.tick();
    assert_eq!(hits(&bench), 2);
    // After ten days of sleep once, not ten times.
    bench.pass(10 * DAY);
    bench.tick();
    bench.tick();
    assert_eq!(hits(&bench), 3);

    // Failures: silent, then again after 1 hour, 4 hours, and daily.
    bench.server.set(MANIFEST, Answer::Status(500));
    bench.pass(DAY + HOUR);
    assert_eq!(bench.tick().error, None);
    assert_eq!(hits(&bench), 4);
    for (wait, expected) in [(HOUR, 5), (4 * HOUR, 6), (DAY, 7), (DAY, 8)] {
        bench.pass(wait - 1);
        bench.tick();
        assert_eq!(hits(&bench), expected - 1);
        bench.pass(1);
        assert_eq!(bench.tick().state, UpdateState::Idle);
        assert_eq!(hits(&bench), expected);
    }

    // Switched off: only by hand, and then it asks before it downloads.
    bench.set((true, false, Channel::Stable));
    bench.pass(30 * DAY);
    bench.publish(&bench.release_of("0.5.0", NOW + 40 * 86_400));
    bench.tick();
    assert_eq!(hits(&bench), 8);
    let status = bench.check();
    assert_eq!(
        (status.state, status.wait_reason),
        (UpdateState::Available, Some(WaitReason::AskFirst))
    );
    assert_eq!((hits(&bench), bench.server.hits(FILE)), (9, 0));
}

/// No network at all, first for the check and then for the file.
#[test]
fn offline_waits_and_tries_again_by_itself() {
    let bench = Bench::new();
    bench.publish(&bench.release());
    // A port that nobody listens on.
    let nowhere = "http://127.0.0.1:1/file";
    let mut release = bench.release();
    release.text["platforms"][TARGET]["url"] = json!(nowhere);
    bench.publish(&release);
    let status = bench.tick();
    let error = status.error.clone().expect("error");
    assert_eq!(
        (status.state, error.code),
        (UpdateState::Failed, UpdateError::Offline)
    );
    assert!(error.retry_at.is_some_and(|at| at > NOW * 1000));

    let looks = bench.server.hits(MANIFEST);
    bench.pass(HOUR);
    bench.updates.tick();
    let quiet = lock(&bench.told).last().expect("status").quiet;
    let status = bench.settled();
    assert_eq!(
        (status.state, code(&status)),
        (UpdateState::Failed, Some(UpdateError::Offline))
    );
    assert!(quiet, "it had started by itself");
    assert_eq!(
        bench.server.hits(MANIFEST),
        looks,
        "the file, not the manifest, was tried again"
    );
}

#[test]
fn a_missing_or_damaged_record_means_the_defaults() {
    let directory = tempfile::tempdir().expect("directory");
    assert_eq!(Record::load(directory.path()), Record::default());
    let mut record = Record {
        automatic: false,
        channel: Channel::Beta,
        stage: Some(7),
        ..Record::default()
    };
    record.remember(Channel::Beta, "key", 5);
    record.remember(Channel::Beta, "key", 3);
    record.failures.insert(Version::new(0, 5, 0), 1);
    record.save(directory.path()).expect("saved");
    assert_eq!(Record::load(directory.path()), record);
    assert_eq!(
        (record.newest(Channel::Beta), record.newest(Channel::Stable)),
        (Some(5), None)
    );
    let path = directory.path().join("state.json");
    for damaged in [
        "",
        "{",
        "[]",
        r#"{"channel":"nightly"}"#,
        r#"{"highest":7}"#,
    ] {
        fs::write(&path, damaged).expect("written");
        assert_eq!(
            Record::load(directory.path()),
            Record::default(),
            "{damaged}"
        );
    }
    let names = fs::read_dir(directory.path()).expect("directory");
    assert_eq!(names.count(), 1, "no temporary file is left");
}

/// Whoever can write the record can still not choose a program: the waiting version is checked like a new one.
#[test]
fn a_forged_record_offers_nothing() {
    let mut bench = Bench::new();
    let forged = bench.release_of("0.9.9", NOW);
    let envelope = String::from_utf8(forged.signed(&Key::new())).expect("text");
    let known = record::Known {
        envelope,
        downloaded: true,
        scheduled: true,
        since: 0,
    };
    let record = Record {
        known: Some(known),
        stage: Some(0),
        ..Record::default()
    };
    let directory = bench.directory.path().join("updates");
    record.save(&directory).expect("saved");
    fs::write(directory.join(file_name(&Version::new(0, 9, 9))), file(7)).expect("file");
    bench.updates = updates(
        &bench.server,
        &bench.system,
        bench.directory.path(),
        bench.keys(),
        &bench.told,
        &bench.asked,
    );
    let status = bench.updates.status();
    assert_eq!((status.state, offered(&status)), (UpdateState::Idle, None));
    assert!(bench.files().is_empty());
    assert_ne!(bench.record().stage, Some(0));
}

#[test]
fn leaving_beta_keeps_what_is_installed_and_drops_what_waits() {
    let bench = Bench::new();
    let beta = bench.release().with("channel", json!("beta"));
    bench
        .server
        .set(BETA, Answer::File(beta.signed(&bench.manifest)));
    bench.publish(&bench.release_of("0.4.0", NOW));
    let status = bench.set((true, true, Channel::Beta));
    assert_eq!(
        (status.state, offered(&status)),
        (UpdateState::Ready, Some("0.5.0"))
    );

    // Offline nobody can say whether stable has it: it is not installed, and it stays.
    bench.server.set(MANIFEST, Answer::Status(500));
    assert_eq!(
        bench.set((true, true, Channel::Stable)).state,
        UpdateState::Ready
    );
    let status = bench.restart();
    assert_eq!(
        (status.state, code(&status)),
        (UpdateState::Ready, Some(UpdateError::Offline))
    );
    assert!(bench.installed().is_empty());
    bench.publish(&bench.release_of("0.4.0", NOW));
    let status = bench.set((true, true, Channel::Beta));
    assert_eq!(status.state, UpdateState::Ready);
    let status = bench.set((true, true, Channel::Stable));
    assert_eq!((status.state, offered(&status)), (UpdateState::Idle, None));
    assert!(bench.files().is_empty());

    // Stable has caught up with the same files: nothing is fetched again.
    bench.set((true, true, Channel::Beta));
    let hits = bench.server.hits(FILE);
    bench.publish(&bench.release_of("0.5.0", NOW + 60));
    let status = bench.set((true, true, Channel::Stable));
    assert_eq!(
        (status.state, bench.server.hits(FILE)),
        (UpdateState::Ready, hits)
    );
    assert_eq!(status.offer.expect("offer").channel, Channel::Stable);
}

#[test]
fn the_installer_gets_a_verified_file_once_and_failures_lead_to_the_student() {
    let bench = Bench::new();
    bench.publish(&bench.release());
    bench.tick();
    // The interface is not ready, or the student closed the question.
    for (result, expected) in [
        (PreparedResult::Unsaved, Some(UpdateError::Unsaved)),
        (PreparedResult::Cancelled, None),
    ] {
        bench.updates.restart();
        let question = lock(&bench.asked).last().cloned().expect("a question");
        assert_eq!(
            (question.reason, question.deadline),
            (PrepareReason::Restart, NOW * 1000 + 10_000)
        );
        bench
            .updates
            .prepared(question.token - 1, PreparedResult::Ready);
        assert_eq!(
            bench.updates.status().state,
            UpdateState::Preparing,
            "an answer to an old question"
        );
        bench.updates.prepared(question.token, result);
        let status = bench.updates.status();
        assert_eq!(
            (status.state, code(&status)),
            (UpdateState::Ready, expected)
        );
        bench
            .updates
            .prepared(question.token, PreparedResult::Ready);
    }
    assert!(bench.installed().is_empty());

    // Offline is no obstacle; a first failure is shown, the next day it waits again, a second one ends it.
    bench.server.set(MANIFEST, Answer::Status(500));
    *lock(&bench.system.installer) = Err(UpdateError::Installer);
    bench.restart();
    let status = wait(&bench, UpdateState::Failed);
    assert_eq!(code(&status), Some(UpdateError::Installer));
    bench.publish(&bench.release());
    bench.pass(DAY + HOUR);
    assert_eq!(bench.tick().state, UpdateState::Ready);
    assert_eq!(bench.server.hits(FILE), 1);
    lock(&bench.system.installed).clear();
    bench.restart();
    let status = wait(&bench, UpdateState::Manual);
    assert_eq!(status.manual_reason, Some(ManualReason::RepeatedFailure));
    assert!(bench.files().is_empty());
    assert_eq!(
        bench.check().manual_reason,
        Some(ManualReason::RepeatedFailure)
    );
    // Another version starts anew.
    bench.publish(&bench.release_of("0.5.1", NOW));
    assert_eq!(bench.check().state, UpdateState::Ready);
}

fn wait(bench: &Bench, state: UpdateState) -> UpdateStatus {
    for _ in 0..12_000 {
        let status = bench.updates.status();
        if status.state == state {
            return status;
        }
        thread::sleep(Duration::from_millis(5));
    }
    panic!("never {state:?}: {:?}", bench.updates.status());
}

/// "Update now" on a security update: downloads and goes straight on.
#[test]
fn a_security_update_is_installed_as_soon_as_it_is_downloaded() {
    let mut bench = Bench::new();
    bench.set((false, true, Channel::Stable));
    bench.publish(&bench.release().with("securityMinimum", json!("0.5.0")));
    let status = bench.check();
    assert_eq!(status.state, UpdateState::Available);
    let status = bench.updates.restart();
    assert!(status.then_restart && !status.quiet && status.state == UpdateState::Downloading);
    wait(&bench, UpdateState::Preparing);
    // The question follows the state.
    for _ in 0..12_000 {
        if lock(&bench.asked).len() == 1 {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(lock(&bench.asked).len(), 1);
    // The online features stay off after a restart too, before anything is fetched.
    bench.start_again();
    let status = bench.updates.status();
    assert_eq!(status.state, UpdateState::Ready);
    assert!(status.security.is_some_and(|security| security.online_off));
}

#[test]
fn a_computer_that_cannot_update_itself_says_so_before_the_download() {
    let bench = Bench::new();
    bench.publish(&bench.release());
    bench.system.is_writable.store(false, Ordering::Relaxed);
    let status = bench.tick();
    assert_eq!(
        (status.state, status.manual_reason),
        (UpdateState::Manual, Some(ManualReason::NotWritable))
    );
    let bench = Bench::new();
    let mut release = bench.release().with("manualOnly", json!(true));
    release.text["platforms"] = json!({});
    bench.publish(&release);
    let status = bench.tick();
    assert_eq!(
        (status.state, status.manual_reason),
        (UpdateState::Manual, Some(ManualReason::Keys))
    );
    assert_eq!(bench.server.hits(FILE), 0);
}

/// The end of one piece of work must not stop the next one, which may begin at the same moment.
#[test]
fn the_end_of_a_step_stops_only_older_work() {
    let bench = Bench::new();
    let work = || async_runtime::spawn(std::future::pending());
    *lock(&bench.updates.0.task) = Some((6, work()));
    bench.updates.end_before(5);
    bench.updates.end_before(6);
    assert!(lock(&bench.updates.0.task).is_some());
    bench.updates.end_before(7);
    assert!(lock(&bench.updates.0.task).is_none());
}

#[test]
fn work_that_was_given_up_changes_nothing() {
    // Switching automatic updates off drops a quiet download.
    let bench = Bench::with(SHORT);
    bench.publish(&bench.release());
    bench.server.set(FILE, Answer::Stall(file(7), 10));
    bench.updates.tick();
    wait(&bench, UpdateState::Downloading);
    let status = bench.set((false, true, Channel::Stable));
    assert_eq!(
        (status.state, status.wait_reason),
        (UpdateState::Available, Some(WaitReason::AskFirst))
    );
    assert!(!status.options.automatic && status.automatic_available);
    thread::sleep(SHORT.budget(BYTES) + Duration::from_millis(200));
    assert_eq!(bench.updates.status(), status);
    // And on again fetches it at once.
    bench.server.set(FILE, Answer::File(file(7)));
    assert_eq!(
        bench.set((true, true, Channel::Stable)).state,
        UpdateState::Ready
    );

    // One that the student asked for goes on.
    let bench = Bench::new();
    bench.set((false, true, Channel::Stable));
    bench.publish(&bench.release());
    bench.check();
    bench.server.set(
        FILE,
        Answer::Slow(file(7), BYTES / 4, Duration::from_millis(30)),
    );
    bench.updates.download();
    assert_eq!(
        bench.set((false, false, Channel::Stable)).state,
        UpdateState::Ready
    );
}

#[test]
fn the_test_server_is_only_a_dev_dependency() {
    let manifest = include_str!("../../Cargo.toml");
    let (app, tests) = manifest.split_once("[dev-dependencies]").expect("section");
    assert!(!app.contains("tabula-update-server") && tests.contains("tabula-update-server"));
}

/// UPDATES §3.6: the data can be newer than the program, after somebody installed an older one by hand.
#[test]
fn a_version_older_than_the_students_database_is_not_offered() {
    let bench = Bench::new();
    let profile = bench.directory.path().join("profile");
    let device = tabula_store::Device {
        id: "7AB0DE30-0000-4000-8000-000000000001".parse().expect("id"),
        hlc_node: 1,
    };
    drop(tabula_store::Store::open(&profile, device, NOW * 1000).expect("store"));
    let written = tabula_store::Reader::open(&profile).and_then(|reader| reader.schema_version());
    assert_eq!(written.expect("version"), tabula_store::SCHEMA_VERSION);
    // As a newer app would leave it. The program itself writes 3 here.
    let database = rusqlite::Connection::open(profile.join("tabula.db")).expect("database");
    database
        .pragma_update(None, "user_version", 5)
        .expect("version 5");
    drop(database);

    bench.publish(&bench.release().with("databaseSchema", json!(4)));
    let status = bench.check();
    assert_eq!((status.state, offered(&status)), (UpdateState::Idle, None));
    bench.publish(
        &bench
            .release_of("0.5.0", NOW)
            .with("databaseSchema", json!(5)),
    );
    assert_eq!(bench.check().state, UpdateState::Ready);
}

/// Until the first stable release there is no stable manifest.
#[test]
fn a_channel_without_a_manifest_is_up_to_date_and_no_error() {
    let mut bench = Bench::with(SHORT);
    // Whatever the reserve says, if it is no manifest.
    for reserve in [
        Answer::Status(404),
        Answer::File(b"<html>".to_vec()),
        Answer::Silent,
    ] {
        bench.server.set(RESERVE, reserve);
        let status = bench.check();
        assert_eq!((status.state, &status.error), (UpdateState::Idle, &None));
        assert_eq!(status.last_checked_at, None, "nothing signed was seen");
    }
    // Asked once a day like any other, also after a restart.
    let hits = bench.server.hits(MANIFEST);
    bench.start_again();
    bench.tick();
    assert_eq!(bench.server.hits(MANIFEST), hits);
    bench.pass(DAY + HOUR);
    bench.tick();
    assert_eq!(bench.server.hits(MANIFEST), hits + 1);

    // Another answer of the first address is a failure, and so is 404 once a manifest was seen.
    bench.server.set(MANIFEST, Answer::Status(500));
    assert_eq!(code(&bench.check()), Some(UpdateError::Server));
    bench.publish(&bench.release_of("0.4.0", NOW));
    assert_eq!(bench.check().state, UpdateState::Idle);
    bench.server.set(MANIFEST, Answer::Status(404));
    assert_eq!(code(&bench.check()), Some(UpdateError::Server));

    // A beta that waits goes when the student leaves for a stable channel that is still empty.
    let bench = Bench::new();
    let beta = bench.release().with("channel", json!("beta"));
    bench
        .server
        .set(BETA, Answer::File(beta.signed(&bench.manifest)));
    assert_eq!(
        bench.set((true, true, Channel::Beta)).state,
        UpdateState::Ready
    );
    assert_eq!(
        bench.set((true, true, Channel::Stable)).state,
        UpdateState::Idle
    );
    assert!(bench.files().is_empty());
}

#[test]
fn the_notes_follow_the_language_of_the_interface() {
    let mut bench = Bench::new();
    bench.publish(&bench.release());
    let language = |status: UpdateStatus| status.offer.expect("offer").lines_language;
    assert_eq!(
        language(bench.check()),
        "sk",
        "of the system, until the interface says"
    );
    assert_eq!(language(bench.updates.status_in("en")), "en");
    let entry = &bench.updates.notes("sk")[0];
    assert_eq!(
        (entry.language.as_str(), entry.lines[0].as_str()),
        ("sk", "Rýchlejšie hľadanie")
    );
    // Not translated: English, not the language of the system. Also for what is found later.
    let status = bench.updates.status_in("de");
    assert_eq!(language(status.clone()), "en");
    assert_eq!(
        bench.updates.status_in("de"),
        status,
        "the same again is no change"
    );
    bench.publish(&bench.release_of("0.6.0", NOW));
    bench.pass(DAY + HOUR);
    assert_eq!(language(bench.tick()), "en");
    bench.start_again();
    assert_eq!(language(bench.updates.status_in("sk")), "sk");
}

/// A refused certificate is not "Waiting for internet": that would be tried again without end.
#[test]
fn a_failed_tls_handshake_is_not_offline() {
    let _ = Bench::new();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("port");
    let address = format!("https://{}/x", listener.local_addr().expect("address"));
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("connection");
        // Read first: closing with unread data would be a broken connection instead.
        let _ = std::io::Read::read(&mut stream, &mut [0; 4096]).expect("hello");
        stream.write_all(b"this is not TLS at all").expect("answer");
    });
    let transport = Transport {
        limits: Limits::NORMAL,
        is_local: false,
    };
    let client = transport.client().expect("client");
    let found = async_runtime::block_on(net::manifest(&client, &address, PATIENT.manifest));
    assert_eq!(found, Err(UpdateError::Server));
    server.join().expect("server");
    let nowhere = "https://127.0.0.1:1/x";
    let found = async_runtime::block_on(net::manifest(&client, nowhere, Limits::NORMAL.manifest));
    assert_eq!(found, Err(UpdateError::Offline));
}

/// What the student asked for is tried again, less and less often, but not on a connection that costs money.
#[test]
fn a_download_the_student_asked_for_waits_for_a_free_connection() {
    let bench = Bench::new();
    bench.set((false, true, Channel::Stable));
    let mut release = bench.release();
    release.text["platforms"][TARGET]["url"] = json!("http://127.0.0.1:1/file");
    bench.publish(&release);
    bench.check();
    bench.updates.download();
    let mut status = bench.settled();
    for wait in [5, 10, 20, 40] {
        let at = status.error.expect("error").retry_at.expect("a time");
        let now = bench.system.now.load(Ordering::Relaxed);
        assert_eq!(at - now, wait * 60_000);
        bench.pass(at - now);
        status = bench.tick();
        assert_eq!(status.state, UpdateState::Failed);
    }
    bench.system.is_metered.store(true, Ordering::Relaxed);
    bench.pass(80 * 60_000);
    let status = bench.tick();
    assert_eq!(
        (status.state, status.wait_reason),
        (UpdateState::Available, Some(WaitReason::Metered))
    );
}

/// A newer version whose file is refused does not take the verified one along.
#[test]
fn a_refused_newer_file_leaves_the_waiting_one_installable() {
    let bench = Bench::new();
    bench.publish(&bench.release());
    assert_eq!(bench.tick().state, UpdateState::Ready);
    let mut newer = bench.release_of("0.6.0", NOW - 60);
    newer.text["platforms"][TARGET]["signature"] = json!("");
    bench.publish(&newer);
    bench.pass(DAY + HOUR);
    let status = bench.tick();
    assert_eq!(
        (status.state, offered(&status), &status.error),
        (UpdateState::Ready, Some("0.5.0"), &None)
    );
    assert_eq!(bench.record().held.len(), 1);
    bench.restart();
    assert_eq!(bench.installed()[0].0, "0.5.0");
}
