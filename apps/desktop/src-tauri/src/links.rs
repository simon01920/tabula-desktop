// SPDX-License-Identifier: AGPL-3.0-only
//! Addresses out of a note go to the system's browser or mail program, never into the app's own window (SECURITY.md §5).

use tauri::Url;

/// As the longest address that a note can hold.
const LONGEST: usize = 4_096;

/// The address as it may be opened: a website over `https:`, or a mail address.
pub fn checked(address: &str) -> Option<Url> {
    if address.encode_utf16().count() > LONGEST {
        return None;
    }
    let url = Url::parse(address).ok()?;
    let has_host = url.host_str().is_some_and(|host| !host.is_empty());
    let is_good = match url.scheme() {
        "https" => has_host,
        "mailto" => !url.path().is_empty(),
        _ => false,
    };
    is_good.then_some(url)
}

/// Whether the system took it.
#[cfg(windows)]
pub fn open(url: &Url) -> bool {
    use windows::{Foundation::Uri, System::Launcher, core::HSTRING};
    let launch =
        || Launcher::LaunchUriAsync(&Uri::CreateUri(&HSTRING::from(url.as_str()))?)?.join();
    launch().unwrap_or(false)
}

#[cfg(not(windows))]
pub fn open(url: &Url) -> bool {
    // The address begins with its scheme, so it cannot be taken for an option.
    let done = std::process::Command::new("/usr/bin/open")
        .arg(url.as_str())
        .status();
    done.is_ok_and(|status| status.success())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_websites_and_mail_addresses_leave_the_app() {
        for good in [
            "https://example.org/a?b=1#c",
            "https://192.168.0.1/",
            "mailto:a@example.org",
        ] {
            assert_eq!(checked(good).map(String::from).as_deref(), Some(good));
        }
        let long = format!("https://example.org/{}", "a".repeat(LONGEST));
        for bad in [
            "http://example.org/",
            "file:///C:/Windows/system32/calc.exe",
            "\\\\server\\share\\a.exe",
            "C:\\a.exe",
            "javascript:alert(1)",
            "data:text/html,x",
            "ms-settings:",
            "tabula://x",
            "blob:https://example.org/1",
            "https://",
            "mailto:",
            "-a Calculator",
            "example.org",
            "",
            &long,
        ] {
            assert_eq!(checked(bad), None, "{bad}");
        }
    }
}
