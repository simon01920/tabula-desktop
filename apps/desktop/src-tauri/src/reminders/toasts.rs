// SPDX-License-Identifier: AGPL-3.0-only
//! Windows: toasts that Windows itself keeps until their time. Limits and how each was seen: `spikes/reminders/REPORT.md`
//! §4. A click opens Tabula through a link of its own; buttons would need a COM class and so `unsafe`.

use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};

use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::DateTime;
use windows::System::UserProfile::GlobalizationPreferences;
use windows::UI::Notifications::{
    NotificationSetting, ScheduledToastNotification, ToastNotification, ToastNotificationHistory,
    ToastNotificationManager, ToastNotifier,
};
use windows::core::{HSTRING, Result};
use windows_registry::CURRENT_USER;

use super::texts::{Language, Style};
use super::{Allowed, Group, Held, Kind, Platform, Refused, Toast};

/// Who we are to Windows. The installer writes the first one into the Start-menu shortcut (it is the `identifier` of
/// `tauri.conf.json`); a development build must not mix its reminders with those of the installed app.
pub const IDENTITY: &str = if crate::state::DEV {
    "sk.simondev.tabula.desktop.dev"
} else {
    "sk.simondev.tabula.desktop"
};
const NAME: &str = "Tabula Desktop";
/// 4096 may wait; so many cover two weeks with reminders for every lesson, and take about 2 s the first time.
const BUDGET: usize = 300;
/// Windows noticed a first toast within 20 ms.
const PATIENCE: Duration = Duration::from_secs(5);
/// Between 1601, where Windows starts to count, and 1970.
const EPOCH: i64 = 11_644_473_600_000;

impl From<windows::core::Error> for Refused {
    fn from(error: windows::core::Error) -> Self {
        Refused(format!("{error:?}"))
    }
}

pub struct Toasts {
    /// Also the scheme of the links. As a reversed domain it cannot belong to another program.
    identity: &'static str,
    registered: OnceLock<()>,
}

fn group_name(group: Group) -> &'static str {
    match group {
        Group::Plan => "reminders",
        Group::Snooze => "snooze",
        Group::Last => "last",
        Group::Other => "other",
    }
}

fn group_named(name: &str) -> Group {
    [Group::Plan, Group::Snooze, Group::Last]
        .into_iter()
        .find(|group| group_name(*group) == name)
        .unwrap_or(Group::Other)
}

fn escape(text: &str) -> String {
    let mut out = String::new();
    // XML 1.0 has no control characters and neither of these two, not even escaped.
    for character in text
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '\u{fffe}' | '\u{ffff}'))
    {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(character),
        }
    }
    out
}

/// `extra` goes behind the text, for example the sound.
fn xml(link: &str, lines: &[String], extra: &str) -> String {
    let lines = lines
        .iter()
        .map(|line| format!("<text>{}</text>", escape(line)));
    let lines: String = lines.collect();
    let link = escape(link);
    format!(
        r#"<toast activationType="protocol" launch="{link}"><visual><binding template="ToastGeneric">{lines}</binding></visual>{extra}</toast>"#
    )
}

fn document(xml: &str) -> Result<XmlDocument> {
    let document = XmlDocument::new()?;
    document.LoadXml(&HSTRING::from(xml))?;
    Ok(document)
}

/// What Windows does not keep for us travels in the link: the instant (gone once it is shown), the digest, the item.
fn link(identity: &str, held: &Held) -> String {
    let Held {
        at, digest, source, ..
    } = held;
    format!("{identity}://reminder/{at}/{digest:016x}/{source}")
}

/// `None` for a toast that this version did not make.
fn read(identity: &str, content: &XmlDocument) -> Option<(i64, u64, String)> {
    let launch = content.DocumentElement().ok()?;
    let launch = launch
        .GetAttribute(&HSTRING::from("launch"))
        .ok()?
        .to_string();
    let rest = launch
        .strip_prefix(identity)?
        .strip_prefix("://reminder/")?;
    let mut parts = rest.splitn(3, '/');
    let at = parts.next()?.parse().ok()?;
    let digest = u64::from_str_radix(parts.next()?, 16).ok()?;
    Some((at, digest, parts.next()?.to_owned()))
}

impl Toasts {
    pub fn new(identity: &'static str) -> Self {
        Toasts {
            identity,
            registered: OnceLock::new(),
        }
    }

    fn id(&self) -> HSTRING {
        HSTRING::from(self.identity)
    }

    fn notifier(&self) -> Result<ToastNotifier> {
        ToastNotificationManager::CreateToastNotifierWithId(&self.id())
    }

    fn history() -> Result<ToastNotificationHistory> {
        ToastNotificationManager::History()
    }

    /// The link, so that a click starts this program, and the name, unless the installer's shortcut gives both name and
    /// picture. Written at every start, because the program can move; the uninstaller has to delete them.
    fn register(&self) -> windows_registry::Result<()> {
        if self.registered.get().is_some() {
            return Ok(());
        }
        let program = std::env::current_exe().unwrap_or_default();
        let classes = CURRENT_USER.create(r"Software\Classes")?;
        let link = classes.create(self.identity)?;
        link.set_string("", format!("URL:{NAME}"))?;
        link.set_string("URL Protocol", "")?;
        let command = link.create(r"shell\open\command")?;
        command.set_string("", format!("\"{}\" \"%1\"", program.display()))?;
        if !has_shortcut() {
            let app = classes.create(format!(r"AppUserModelId\{}", self.identity))?;
            app.set_string("DisplayName", NAME)?;
        }
        let _ = self.registered.set(());
        Ok(())
    }

    fn held(&self, group: HSTRING, tag: HSTRING, at: Option<i64>, content: &XmlDocument) -> Held {
        let (planned, digest, source) = read(self.identity, content).unwrap_or_default();
        Held {
            group: group_named(&group.to_string()),
            tag: tag.to_string(),
            at: at.unwrap_or(planned),
            digest,
            source,
        }
    }

    fn scheduled(
        &self,
        notifier: &ToastNotifier,
    ) -> Result<Vec<(Held, ScheduledToastNotification)>> {
        let items = notifier.GetScheduledToastNotifications()?;
        let held = |item: ScheduledToastNotification| {
            let at = item.DeliveryTime()?.UniversalTime / 10_000 - EPOCH;
            let held = self.held(item.Group()?, item.Tag()?, Some(at), &item.Content()?);
            Ok((held, item))
        };
        items.into_iter().map(held).collect()
    }

    fn try_introduce(&self, lines: &[String], visible: bool) -> Result<()> {
        let sound = if visible {
            ""
        } else {
            r#"<audio silent="true"/>"#
        };
        let link = format!("{}://", self.identity);
        let toast =
            ToastNotification::CreateToastNotification(&document(&xml(&link, lines, sound))?)?;
        let name = HSTRING::from("first");
        toast.SetTag(&name)?;
        toast.SetGroup(&name)?;
        toast.SetSuppressPopup(!visible)?;
        self.notifier()?.Show(&toast)?;
        let start = Instant::now();
        while self.allowed() == Allowed::Unknown && start.elapsed() < PATIENCE {
            thread::sleep(Duration::from_millis(20));
        }
        if !visible {
            Self::history()?.RemoveGroupedTagWithId(&name, &name, &self.id())?;
        }
        Ok(())
    }
}

/// Of the installer, for this user or for all.
fn has_shortcut() -> bool {
    let menus = ["APPDATA", "ProgramData"]
        .into_iter()
        .filter_map(std::env::var_os);
    !crate::state::DEV
        && menus.into_iter().any(|menu| {
            let programs =
                std::path::Path::new(&menu).join(r"Microsoft\Windows\Start Menu\Programs");
            programs.join(format!("{NAME}.lnk")).exists()
        })
}

impl Platform for Toasts {
    fn kind(&self) -> Kind {
        Kind::System
    }

    fn budget(&self) -> usize {
        BUDGET
    }

    fn style(&self) -> Style {
        let mut languages = GlobalizationPreferences::Languages().into_iter().flatten();
        let ours = languages.find_map(|tag| match tag.to_string().get(..2) {
            Some("sk") => Some(Language::Slovak),
            Some("en") => Some(Language::English),
            _ => None,
        });
        let clocks = GlobalizationPreferences::Clocks().and_then(|clocks| clocks.GetAt(0));
        Style {
            language: ours.unwrap_or(Language::English),
            is_24_hours: clocks.map_or(true, |clock| clock != "12HourClock"),
        }
    }

    fn allowed(&self) -> Allowed {
        match self.notifier().and_then(|notifier| notifier.Setting()) {
            Ok(NotificationSetting::Enabled) => Allowed::Yes,
            Ok(
                NotificationSetting::DisabledForApplication | NotificationSetting::DisabledForUser,
            ) => Allowed::No,
            Ok(NotificationSetting::DisabledByGroupPolicy) => Allowed::ByPolicy,
            // "Element not found" for an app that never showed a toast.
            _ => Allowed::Unknown,
        }
    }

    fn introduce(&self, lines: &[String], visible: bool) -> std::result::Result<(), Refused> {
        Ok(self.try_introduce(lines, visible)?)
    }

    fn held(&self) -> std::result::Result<Vec<Held>, Refused> {
        let items = self.scheduled(&self.notifier()?)?;
        Ok(items.into_iter().map(|(held, _)| held).collect())
    }

    fn cancel(&self, toasts: &[Held]) -> std::result::Result<(), Refused> {
        let notifier = self.notifier()?;
        let mut items = self.scheduled(&notifier)?;
        for toast in toasts {
            if let Some(index) = items.iter().position(|(held, _)| held == toast) {
                notifier.RemoveFromSchedule(&items.swap_remove(index).1)?;
            }
        }
        Ok(())
    }

    fn shown(&self) -> std::result::Result<Vec<Held>, Refused> {
        let toasts = Self::history()?.GetHistoryWithId(&self.id())?;
        let held = |toast: ToastNotification| {
            Ok(self.held(toast.Group()?, toast.Tag()?, None, &toast.Content()?))
        };
        Ok(toasts.into_iter().map(held).collect::<Result<_>>()?)
    }

    fn retract(&self, toasts: &[Held]) -> std::result::Result<(), Refused> {
        let history = Self::history()?;
        for toast in toasts.iter().filter(|toast| toast.group != Group::Other) {
            let (tag, group) = (
                HSTRING::from(&toast.tag),
                HSTRING::from(group_name(toast.group)),
            );
            history.RemoveGroupedTagWithId(&tag, &group, &self.id())?;
        }
        Ok(())
    }

    fn add(&self, toast: &Toast) -> std::result::Result<(), Refused> {
        let content = document(&xml(&link(self.identity, &toast.held), &toast.lines, ""))?;
        let time = DateTime {
            UniversalTime: (toast.held.at + EPOCH) * 10_000,
        };
        let item = ScheduledToastNotification::CreateScheduledToastNotification(&content, time)?;
        item.SetTag(&HSTRING::from(&toast.held.tag))?;
        item.SetGroup(&HSTRING::from(group_name(toast.held.group)))?;
        Ok(self.notifier()?.AddToSchedule(&item)?)
    }

    fn show(&self, toast: &Toast) -> std::result::Result<(), Refused> {
        let content = document(&xml(&link(self.identity, &toast.held), &toast.lines, ""))?;
        let item = ToastNotification::CreateToastNotification(&content)?;
        item.SetTag(&HSTRING::from(&toast.held.tag))?;
        item.SetGroup(&HSTRING::from(group_name(toast.held.group)))?;
        Ok(self.notifier()?.Show(&item)?)
    }

    fn prepare(&self) -> std::result::Result<(), Refused> {
        self.register()
            .map_err(|error| Refused(format!("{error:?}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "sk.simondev.tabula.desktop.test";

    fn toast(lines: &[&str]) -> Toast {
        let lines = lines.iter().map(|line| (*line).to_owned()).collect();
        let source = "lesson/lesson:7AB0DE30-0000-4000-8000-000000000022:2026-10-13".to_owned();
        Toast::new(
            Group::Plan,
            "rem.7e73333a4a49c1fb".to_owned(),
            1_791_903_600_000,
            source,
            lines,
        )
    }

    /// Reading XML does not involve the notification system.
    #[test]
    fn the_link_brings_back_what_windows_forgets() {
        let toast = toast(&["R&D <b>\"x\"</b>\u{1}\u{ffff}", "Zajtra"]);
        let content = document(&xml(&link(ID, &toast.held), &toast.lines, "")).expect("XML");
        let held = &toast.held;
        let expected = (held.at, held.digest, held.source.clone());
        assert_eq!(read(ID, &content), Some(expected));
        assert_eq!(read("another", &content), None);
        let texts = content
            .GetElementsByTagName(&HSTRING::from("text"))
            .expect("texts");
        let first = texts
            .Item(0)
            .and_then(|node| node.InnerText())
            .expect("title");
        assert_eq!(first.to_string(), "R&D <b>\"x\"</b>");
        for group in [Group::Plan, Group::Snooze, Group::Last] {
            assert_eq!(group_named(group_name(group)), group);
        }
    }

    /// Windows refused 5,000 letters and took 4,900.
    #[test]
    fn the_longest_texts_fit() {
        let line = "\u{1f4d0}".repeat(201);
        let quotes = "\"".repeat(201);
        for line in [line, quotes] {
            let toast = toast(&[&line, &line, &line]);
            assert!(xml(&link(ID, &toast.held), &toast.lines, "").len() < 4_900);
        }
    }

    #[test]
    fn the_installed_app_has_the_identity_of_its_shortcut() {
        let config = include_str!("../../tauri.conf.json");
        let config: serde_json::Value = serde_json::from_str(config).expect("JSON");
        let identifier = config["identifier"].as_str().expect("identifier");
        assert_eq!(
            IDENTITY,
            format!("{identifier}.dev"),
            "a test is a development build"
        );
        assert_eq!(config["productName"], NAME, "the name of the shortcut");
    }
}
