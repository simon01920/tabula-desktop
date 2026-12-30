// SPDX-License-Identifier: AGPL-3.0-only
//! The Windows routes. Everything it registers starts with [`BASE`] and `clean` removes it.

use std::collections::BTreeSet;
use std::ffi::c_void;
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::DateTime;
use windows::UI::Notifications::{
    ScheduledToastNotification, ToastNotification, ToastNotificationManager, ToastNotifier,
};
use windows::Win32::Storage::EnhancedStorage::{
    PKEY_AppUserModel_ID, PKEY_AppUserModel_ToastActivatorCLSID,
};
use windows::Win32::System::Com::StructuredStorage::{InitPropVariantFromCLSID, PROPVARIANT};
use windows::Win32::System::Com::*;
use windows::Win32::UI::Notifications::{
    INotificationActivationCallback, INotificationActivationCallback_Impl,
    NOTIFICATION_USER_INPUT_DATA,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use windows::core::{BOOL, GUID, HSTRING, IUnknown, Interface, PCWSTR, Ref, Result, implement};

use crate::plan::{self, LAST, PLAN, SCRIPTED, SNOOZE, Ticker, Toast, xml};

const BASE: &str = "sk.simondev.tabula.desktop.spike";
const CLSID: GUID = GUID::from_u128(0x7d1f3c52_9a44_4c0e_8a57_5b1c0f2e6a91);
const CLSID_KEY: &str = r"HKCU\Software\Classes\CLSID\{7D1F3C52-9A44-4C0E-8A57-5B1C0F2E6A91}";
const TASK: &str = r"\TabulaReminderSpike";
const NO_WINDOW: u32 = 0x0800_0000;

fn now() -> i64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).expect("clock");
    i64::try_from(now.as_millis()).expect("clock")
}

/// To stdout and, for the instances that Windows starts, to a file beside the program.
pub fn log(text: &str) {
    let line = format!("{} pid={} {text}", utc(now()), std::process::id());
    let path = std::env::current_exe()
        .expect("exe")
        .with_file_name("spike.log");
    let file = std::fs::File::options()
        .create(true)
        .append(true)
        .open(path);
    let _ = writeln!(std::io::stdout(), "{line}");
    let _ = writeln!(file.expect("log"), "{line}");
}

fn from_ms(ms: i64) -> DateTime {
    DateTime {
        UniversalTime: (ms + 11_644_473_600_000) * 10_000,
    }
}

fn to_ms(time: DateTime) -> i64 {
    time.UniversalTime / 10_000 - 11_644_473_600_000
}

fn utc(ms: i64) -> String {
    jiff::Timestamp::from_millisecond(ms)
        .expect("time")
        .to_string()
}

fn notifier(aumid: &str) -> Result<ToastNotifier> {
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(aumid))
}

fn document(xml: &str) -> Result<XmlDocument> {
    let document = XmlDocument::new()?;
    document.LoadXml(&HSTRING::from(xml))?;
    Ok(document)
}

fn add(notifier: &ToastNotifier, toast: &Toast) -> Result<()> {
    let item = ScheduledToastNotification::CreateScheduledToastNotification(
        &document(&toast.xml)?,
        from_ms(toast.at),
    )?;
    item.SetTag(&HSTRING::from(&toast.tag))?;
    item.SetGroup(&HSTRING::from(toast.group))?;
    notifier.AddToSchedule(&item)
}

fn pending(notifier: &ToastNotifier) -> Result<(Vec<ScheduledToastNotification>, Vec<Toast>)> {
    let items: Vec<_> = notifier
        .GetScheduledToastNotifications()?
        .into_iter()
        .collect();
    let toast = |item: &ScheduledToastNotification| {
        let group = item.Group()?.to_string();
        Ok(Toast {
            group: [PLAN, SNOOZE, LAST]
                .into_iter()
                .find(|name| *name == group)
                .unwrap_or(""),
            tag: item.Tag()?.to_string(),
            at: to_ms(item.DeliveryTime()?),
            xml: item.Content()?.GetXml()?.to_string(),
        })
    };
    let toasts = items.iter().map(toast).collect::<Result<_>>()?;
    Ok((items, toasts))
}

fn shown(aumid: &str) -> Result<BTreeSet<(String, i64)>> {
    let history = ToastNotificationManager::History()?.GetHistoryWithId(&HSTRING::from(aumid))?;
    history
        .into_iter()
        .map(|toast| {
            let xml = toast.Content()?.GetXml()?.to_string();
            Ok((toast.Tag()?.to_string(), plan::instant(&xml).unwrap_or(0)))
        })
        .collect()
}

/// Makes the system's list equal to `wanted`; snoozed reminders stay while `is_open`.
fn sync(aumid: &str, wanted: &[Toast], is_open: impl Fn(&Toast) -> bool) -> Result<(usize, usize)> {
    let notifier = notifier(aumid)?;
    // Compared in the form in which Windows gives the text back.
    let mut wanted = wanted.to_vec();
    for toast in &mut wanted {
        toast.xml = document(&toast.xml)?.GetXml()?.to_string();
    }
    let (items, known) = pending(&notifier)?;
    let (remove, missing) = plan::reconcile(&known, &wanted, is_open);
    for index in &remove {
        notifier.RemoveFromSchedule(&items[*index])?;
    }
    let shown = if missing.is_empty() {
        BTreeSet::new()
    } else {
        shown(aumid)?
    };
    let new = plan::to_add(missing, &shown, now());
    for toast in &new {
        // Due while we were working and never scheduled: Windows refuses a time in the past.
        if let Err(error) = add(&notifier, toast) {
            if toast.at > now() {
                return Err(error);
            }
            show(&notifier, toast)?;
        }
    }
    Ok((remove.len(), new.len()))
}

/// Windows drops the scheduled toasts of an identity that never showed one, without an error. Its setting cannot be read
/// then. One toast, here without popup and sound, makes it known. Returns whether scheduling can be trusted.
fn prime(aumid: &str) -> Result<bool> {
    let notifier = notifier(aumid)?;
    if notifier.Setting().is_ok() {
        return Ok(true);
    }
    let text = r#"<toast><visual><binding template="ToastGeneric"><text>Reminders are on</text></binding></visual><audio silent="true"/></toast>"#;
    let toast = ToastNotification::CreateToastNotification(&document(text)?)?;
    toast.SetTag(&HSTRING::from("prime"))?;
    toast.SetGroup(&HSTRING::from("prime"))?;
    toast.SetSuppressPopup(true)?;
    notifier.Show(&toast)?;
    let start = Instant::now();
    while notifier.Setting().is_err() && start.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(20));
    }
    log(&format!(
        "prime: setting {:?} after {:?}",
        notifier.Setting(),
        start.elapsed()
    ));
    ToastNotificationManager::History()?.RemoveGroupedTagWithId(
        &HSTRING::from("prime"),
        &HSTRING::from("prime"),
        &HSTRING::from(aumid),
    )?;
    Ok(notifier.Setting().is_ok())
}

/// Before COM calls of our own. Scheduling does without: WinRT starts what it needs.
fn com() -> Result<()> {
    // SAFETY: once per process, before any other COM call of this thread.
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok() }
}

fn show(notifier: &ToastNotifier, toast: &Toast) -> Result<()> {
    let item = ToastNotification::CreateToastNotification(&document(&toast.xml)?)?;
    item.SetTag(&HSTRING::from(&toast.tag))?;
    item.SetGroup(&HSTRING::from(toast.group))?;
    notifier.Show(&item)
}

fn tool(program: &str, args: &[&str]) -> bool {
    let done = Command::new(program)
        .args(args)
        .creation_flags(NO_WINDOW)
        .output();
    let done = done.expect(program);
    if !done.status.success() {
        log(&format!(
            "{program} {args:?}: {}",
            String::from_utf8_lossy(&done.stderr).trim()
        ));
    }
    done.status.success()
}

fn app_key(aumid: &str) -> String {
    format!(r"HKCU\Software\Classes\AppUserModelId\{aumid}")
}

fn link() -> std::path::PathBuf {
    let programs = std::env::var_os("APPDATA").expect("APPDATA");
    std::path::PathBuf::from(programs)
        .join(r"Microsoft\Windows\Start Menu\Programs\Tabula Reminder Spike.lnk")
}

/// `activator`: the program that Windows starts for a click.
fn register(aumid: &str, by_link: bool, activator: bool) -> Result<()> {
    com()?;
    let exe = std::env::current_exe().expect("exe");
    let exe = exe.to_str().expect("exe");
    if activator {
        let key = format!(r"{CLSID_KEY}\LocalServer32");
        tool(
            "reg",
            &["add", &key, "/ve", "/d", &format!("\"{exe}\""), "/f"],
        );
    }
    if !by_link {
        let key = app_key(aumid);
        tool(
            "reg",
            &[
                "add",
                &key,
                "/v",
                "DisplayName",
                "/d",
                "Tabula reminder spike",
                "/f",
            ],
        );
        if activator {
            let clsid = CLSID_KEY.rsplit('\\').next().expect("clsid");
            tool(
                "reg",
                &["add", &key, "/v", "CustomActivator", "/d", clsid, "/f"],
            );
        }
        return Ok(());
    }
    unsafe {
        let shortcut: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        shortcut.SetPath(&HSTRING::from(exe))?;
        let store: IPropertyStore = shortcut.cast()?;
        store.SetValue(&PKEY_AppUserModel_ID, &PROPVARIANT::from(aumid))?;
        if activator {
            let clsid = InitPropVariantFromCLSID(&CLSID)?;
            store.SetValue(&PKEY_AppUserModel_ToastActivatorCLSID, &clsid)?;
        }
        store.Commit()?;
        shortcut
            .cast::<IPersistFile>()?
            .Save(&HSTRING::from(link().as_path()), true)
    }
}

/// Without the class: a click must then not start us.
fn unregister(aumid: &str) {
    tool("reg", &["delete", &app_key(aumid), "/f"]);
    let _ = std::fs::remove_file(link());
}

#[implement(INotificationActivationCallback)]
struct Activator;

impl INotificationActivationCallback_Impl for Activator_Impl {
    fn Activate(
        &self,
        aumid: &PCWSTR,
        args: &PCWSTR,
        data: *const NOTIFICATION_USER_INPUT_DATA,
        count: u32,
    ) -> Result<()> {
        // SAFETY: Windows passes valid strings and `count` entries for the time of the call.
        unsafe {
            let read = |text: &PCWSTR| {
                if text.is_null() {
                    String::new()
                } else {
                    text.to_string().unwrap_or_default()
                }
            };
            let inputs = if data.is_null() {
                &[][..]
            } else {
                std::slice::from_raw_parts(data, count as usize)
            };
            let inputs: Vec<_> = inputs
                .iter()
                .map(|i| (read(&i.Key), read(&i.Value)))
                .collect();
            log(&format!(
                "ACTIVATED app={} args={} inputs={inputs:?}",
                read(aumid),
                read(args)
            ));
        }
        Ok(())
    }
}

#[implement(IClassFactory)]
struct Factory;

impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(
        &self,
        _: Ref<IUnknown>,
        iid: *const GUID,
        out: *mut *mut c_void,
    ) -> Result<()> {
        let object: IUnknown = Activator.into();
        // SAFETY: COM passes valid pointers.
        unsafe { object.query(iid, out).ok() }
    }

    fn LockServer(&self, _: BOOL) -> Result<()> {
        Ok(())
    }
}

/// Started by Windows for a click: answers it, then ends.
fn serve(time: Duration) -> Result<()> {
    log(&format!(
        "SERVER started with {:?}",
        std::env::args().skip(1).collect::<Vec<_>>()
    ));
    let factory: IClassFactory = Factory.into();
    // SAFETY: plain COM registration; the factory outlives it.
    unsafe {
        let cookie =
            CoRegisterClassObject(&CLSID, &factory, CLSCTX_LOCAL_SERVER, REGCLS_MULTIPLEUSE)?;
        std::thread::sleep(time);
        CoRevokeClassObject(cookie)
    }
}

fn limits(aumid: &str) -> Result<()> {
    let notifier = notifier(aumid)?;
    let year = 365 * 86_400_000;
    let try_add = |name: &str, tag: &str, at: i64, body: &str| {
        let toast = Toast {
            group: PLAN,
            tag: tag.to_owned(),
            at,
            xml: xml("Limit", body, "task/x", false),
        };
        log(&format!("limit {name}: {:?}", add(&notifier, &toast)));
    };
    try_add("1 s in the past", "past", now() - 1000, "");
    for years in [1, 10, 100, 1000] {
        try_add(
            &format!("{years} years ahead"),
            "far",
            now() + years * year,
            "",
        );
    }
    for length in [16, 32, 62, 63, 64] {
        try_add(
            &format!("tag of {length}"),
            &"t".repeat(length),
            now() + year,
            "",
        );
    }
    for length in [4_000, 4_900, 5_000] {
        try_add(
            &format!("text of {length}"),
            "long",
            now() + year,
            &"a".repeat(length),
        );
    }
    try_add(
        "text of 2600 times \u{10d}",
        "long",
        now() + year,
        &"\u{10d}".repeat(2_600),
    );
    sync(aumid, &[], |_| false)?;
    let start = Instant::now();
    let mut count = 0;
    let error = loop {
        let toast = Toast {
            group: PLAN,
            tag: format!("n{count}"),
            at: now() + year,
            xml: xml("Limit", "", "task/x", false),
        };
        match add(&notifier, &toast) {
            Ok(()) if count < 5_000 => count += 1,
            result => break result,
        }
    };
    log(&format!(
        "limit count: {count} added in {:?}, then {error:?}",
        start.elapsed()
    ));
    let start = Instant::now();
    sync(aumid, &[], |_| false)?;
    log(&format!(
        "removed in {:?}, pending {}",
        start.elapsed(),
        pending(&notifier)?.0.len()
    ));
    Ok(())
}

pub fn run(args: &[String]) -> Result<()> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let aumid = |name: &str| format!("{BASE}.{name}");
    let seconds = |text: &str| text.parse::<i64>().expect("seconds") * 1000;
    match args[..] {
        ["-Embedding"] | ["-ToastActivated"] => {
            com()?;
            serve(Duration::from_secs(5))?
        }
        ["register", name, kind] => {
            register(&aumid(name), kind.contains("link"), kind.contains("com"))?
        }
        ["unregister", name] => unregister(&aumid(name)),
        ["prime", name] => log(&format!("{name}: primed {}", prime(&aumid(name))?)),
        // One toast due in 5 s, replaced by a new text as fast as possible until it has fired. It must come once.
        ["race", name] => {
            let (id, at) = (aumid(name), now() + 5_000);
            let mut runs = 0;
            let (mut added, mut late) = (0, 0);
            while now() < at + 2_000 {
                runs += 1;
                let text = xml(
                    &format!("Race {runs}"),
                    "",
                    &plan::source("task/x", at),
                    false,
                );
                let wanted = Toast {
                    group: PLAN,
                    tag: "race".to_owned(),
                    at,
                    xml: text,
                };
                let count = sync(&id, &[wanted], |_| true)?.1;
                added += count;
                late += if now() >= at { count } else { 0 };
            }
            log(&format!(
                "race: {runs} runs, {added} added, {late} of them after the time, shown {:?}",
                shown(&id)?
            ));
        }
        ["setting", name] => log(&format!(
            "{name}: setting {:?}",
            notifier(&aumid(name))?.Setting()
        )),
        ["add", name, tag, after, title] => {
            let toast = Toast {
                group: if tag.starts_with("snooze") {
                    SNOOZE
                } else {
                    PLAN
                },
                tag: tag.to_owned(),
                at: now() + seconds(after),
                xml: xml(title, "Synthetic reminder", &format!("task/{tag}"), true),
            };
            add(&notifier(&aumid(name))?, &toast)?;
            log(&format!("{name}: scheduled {tag} for {}", utc(toast.at)));
        }
        ["show", name, tag] => {
            let toast = Toast {
                group: PLAN,
                tag: tag.to_owned(),
                at: 0,
                xml: xml(tag, "Shown at once", "task/x", true),
            };
            show(&notifier(&aumid(name))?, &toast)?;
            log(&format!("{name}: shown {tag}"));
        }
        ["pending", name] => {
            let (items, toasts) = pending(&notifier(&aumid(name))?)?;
            log(&format!("{name}: {} pending", items.len()));
            for (item, toast) in items.iter().zip(&toasts) {
                log(&format!(
                    "  {} {} id={} {}",
                    utc(toast.at),
                    toast.tag,
                    item.Id()?,
                    toast.xml
                ));
            }
        }
        ["history", name] => {
            let history = ToastNotificationManager::History()?
                .GetHistoryWithId(&HSTRING::from(aumid(name)))?;
            let tags: Vec<_> = history
                .into_iter()
                .map(|t| t.Tag().map(|t| t.to_string()))
                .collect();
            log(&format!("{name}: in the notification centre {tags:?}"));
        }
        // The plan of the fixture, moved to today: 14 days with their real distances.
        ["sync", name, kind, day] => {
            let shift = day.parse::<i64>().expect("start");
            let mut database = plan::fixture();
            let mut zone = "Europe/Bratislava";
            match kind {
                "base" => {}
                "edited" => {
                    let known = plan::toasts(&database, zone, SCRIPTED, 0);
                    let planned = |task: &tabula_core::TaskItem| {
                        known
                            .iter()
                            .any(|t| t.xml.contains(&format!("task/{}", task.id)))
                    };
                    let mut planned = database
                        .tasks
                        .iter()
                        .enumerate()
                        .filter(|(_, t)| planned(t))
                        .map(|(i, _)| i);
                    let (first, second) =
                        (planned.next().expect("task"), planned.next().expect("task"));
                    database.tasks[second].title = "Renamed & <moved>".to_owned();
                    database.tasks.remove(first);
                }
                "zone" => zone = "Europe/London",
                _ => panic!("kind"),
            }
            let wanted = plan::toasts(&database, zone, SCRIPTED, shift - SCRIPTED);
            let notifier = notifier(&aumid(name))?;
            let (removed, added) = sync(&aumid(name), &wanted, |_| true)?;
            let now = pending(&notifier)?.1.len();
            log(&format!(
                "{name}: {kind}: wanted {}, removed {removed}, added {added}, pending {now}",
                wanted.len()
            ));
        }
        ["limits", name] => limits(&aumid(name))?,
        // The route of a running app, with a clock that jumps by `jump` after 10 s.
        ["running", name, jump] => {
            let notifier = notifier(&aumid(name))?;
            let (start, jump) = (now(), seconds(jump));
            let toast = |tag: &str, after: i64| Toast {
                group: PLAN,
                tag: tag.to_owned(),
                at: start + after,
                xml: xml(tag, "From the running app", "task/x", false),
            };
            let plan = [
                toast("run-5s", 5_000),
                toast("run-11min", 660_000),
                toast("run-just-before-wake", jump + 8_000),
            ];
            let (mut ticker, began) = (Ticker::default(), Instant::now());
            while began.elapsed() < Duration::from_secs(20) {
                let clock = now()
                    + if began.elapsed() > Duration::from_secs(10) {
                        jump
                    } else {
                        0
                    };
                let (due, missed) = ticker.tick(&plan, clock, 300_000);
                for toast in due {
                    show(&notifier, &toast)?;
                    log(&format!(
                        "running: shown {}, {} ms late",
                        toast.tag,
                        clock - toast.at
                    ));
                }
                for toast in missed {
                    log(&format!(
                        "running: missed {}, {} s late",
                        toast.tag,
                        (clock - toast.at) / 1000
                    ));
                }
                std::thread::sleep(Duration::from_secs(1));
            }
        }
        // One task of the Task Scheduler that starts us with the other arguments: at a time, or at once with "now".
        // A task is also free of the container that a packaged terminal or editor puts around its children.
        ["task", time, ref rest @ ..] => {
            let exe = std::env::current_exe().expect("exe");
            let run = format!("\"{}\" {}", exe.display(), rest.join(" "));
            let at = if time == "now" { "00:00" } else { time };
            let made = tool(
                "schtasks",
                &[
                    "/create", "/tn", TASK, "/tr", &run, "/sc", "once", "/st", at, "/f",
                ],
            );
            let started = time == "now" && tool("schtasks", &["/run", "/tn", TASK]);
            log(&format!(
                "task {time} {rest:?}: made {made}, started {started}"
            ));
        }
        // Whether this process sees the registrations.
        ["see", name] => {
            let key = tool("reg", &["query", &app_key(&aumid(name))]);
            let class = tool("reg", &["query", CLSID_KEY]);
            log(&format!(
                "see {name}: identity {key}, class {class}, link {}",
                link().exists()
            ));
        }
        // What a click does, without a click.
        ["activate"] => unsafe {
            com()?;
            let object: INotificationActivationCallback =
                CoCreateInstance(&CLSID, None, CLSCTX_LOCAL_SERVER)?;
            object.Activate(&HSTRING::from(BASE), &HSTRING::from("done|from-test"), &[])?;
            log("activate: called");
        },
        ["clean"] => {
            for name in ["none", "reg", "lnk", "new1", "new2", "new3"] {
                let id = aumid(name);
                log(&format!("clean {name}: {:?}", sync(&id, &[], |_| false)));
                let cleared = ToastNotificationManager::History()?.ClearWithId(&HSTRING::from(&id));
                log(&format!("clean {name}: history {cleared:?}"));
                tool("reg", &["delete", &app_key(&id), "/f"]);
                // Windows makes this one itself, for its Settings page.
                let settings =
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
                tool("reg", &["delete", &format!(r"{settings}\{id}"), "/f"]);
            }
            tool("reg", &["delete", CLSID_KEY, "/f"]);
            let _ = std::fs::remove_file(link());
            tool("schtasks", &["/delete", "/tn", TASK, "/f"]);
        }
        _ => log(&format!("unknown: {args:?}")),
    }
    Ok(())
}
