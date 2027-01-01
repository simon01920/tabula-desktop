// SPDX-License-Identifier: AGPL-3.0-only
//! Addresses out of a note go to the system's browser or mail program, never into the app's own window (SECURITY.md §5).

use tauri::Url;

/// As the longest address that a note can hold.
const LONGEST: usize = 4_096;

/// The address as it may be opened: a website over `https:` without a name or password in it, which could pass for the
/// site ("https://bank.example@evil.example"), or one mail address and nothing for the mail program to fill in or attach.
pub fn checked(address: &str) -> Option<Url> {
    if address.encode_utf16().count() > LONGEST {
        return None;
    }
    let url = Url::parse(address).ok()?;
    let has_host = url.host_str().is_some_and(|host| !host.is_empty());
    let has_name = !url.username().is_empty() || url.password().is_some();
    let is_good = match url.scheme() {
        "https" => has_host && !has_name,
        "mailto" => {
            let is_one = url.path().split_once('@').is_some_and(|(name, host)| {
                let is_plain =
                    |part: &str| !part.is_empty() && !part.contains(['@', ',', ';', '%']);
                is_plain(name) && is_plain(host)
            });
            is_one && url.query().is_none() && url.fragment().is_none()
        }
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
            "mailto:a@example.org?subject=x",
            "mailto:a@example.org?attach=C:/Users/x/secret.txt",
            "mailto:a@example.org?bcc=b@example.org&body=x",
            "mailto:a@example.org,b@example.org",
            "mailto:a%0Abcc:b@example.org",
            "mailto:?to=a@example.org",
            "https://bank.example@evil.example/",
            "https://name:word@example.org/",
            "https://:word@example.org/",
            "-a Calculator",
            "example.org",
            "",
            &long,
        ] {
            assert_eq!(checked(bad), None, "{bad}");
        }
    }
}
