// SPDX-License-Identifier: AGPL-3.0-only
//! Websites in a note (EDITOR.md §2.4, SECURITY.md §4.2): the one question the app itself asks a website, when the student makes,
//! retries or refreshes an embed, and where the web view may go. Nothing here writes an address or a title to a log.

mod title;

use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use reqwest::header::{ACCEPT_ENCODING, CONTENT_ENCODING, CONTENT_TYPE, HeaderMap, LOCATION};
use reqwest::{Client, Response, redirect::Policy};
use serde::Serialize;
use tauri::Url;
use tokio::time::{Instant, timeout_at};
use ts_rs::TS;

const REDIRECTS: usize = 5;
const LONGEST: usize = 512 * 1024;
/// For everything together.
const TIME: Duration = Duration::from_secs(5);

/// Of the page itself: whether it may stand in a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum EmbedVerdict {
    Frame,
    /// Its headers say that it may not.
    Refused,
    /// Nobody answered, or not with a web page.
    NoAnswer,
    /// In the student's own network: not asked, and never framed.
    Local,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EmbedAnswer {
    pub verdict: EmbedVerdict,
    pub title: Option<String>,
}

impl From<EmbedVerdict> for EmbedAnswer {
    fn from(verdict: EmbedVerdict) -> Self {
        EmbedAnswer {
            verdict,
            title: None,
        }
    }
}

/// Only for the tests: a server on this computer, with a certificate of its own.
#[derive(Clone, Default)]
struct Asking {
    #[cfg(test)]
    is_local_fine: bool,
    #[cfg(test)]
    certificate: Option<reqwest::Certificate>,
    /// What a name leads to, instead of asking the system.
    #[cfg(test)]
    names: Vec<(&'static str, SocketAddr)>,
    #[cfg(test)]
    time: Option<Duration>,
}

/// `address`: `https:` and without a name or password in it ([`crate::links::checked`]).
pub async fn check(address: Url) -> EmbedAnswer {
    Asking::default().check(address).await
}

impl Asking {
    fn refuses_address(&self, ip: IpAddr) -> bool {
        #[cfg(test)]
        if self.is_local_fine && ip == Ipv4Addr::LOCALHOST {
            return false;
        }
        !is_public(ip)
    }

    fn refuses(&self, url: &Url) -> bool {
        match address_of(url) {
            Some(ip) => self.refuses_address(ip),
            None => is_local(url),
        }
    }

    fn look_up(&self, name: &str) -> std::io::Result<Vec<SocketAddr>> {
        #[cfg(test)]
        if let Some((_, at)) = self.names.iter().find(|(known, _)| *known == name) {
            return Ok(vec![*at]);
        }
        Ok((name, 0).to_socket_addrs()?.collect())
    }

    fn time(&self) -> Duration {
        #[cfg(test)]
        if let Some(time) = self.time {
            return time;
        }
        TIME
    }

    async fn check(&self, address: Url) -> EmbedAnswer {
        let end = Instant::now() + self.time();
        let found = timeout_at(end, self.ask(address)).await;
        let mut response = match found.unwrap_or(Err(EmbedVerdict::NoAnswer)) {
            Ok(response) => response,
            Err(verdict) => return verdict.into(),
        };
        let kind = Kind::of(response.headers());
        let verdict = if refuses_frames(response.headers()) {
            EmbedVerdict::Refused
        } else if response.status().is_success() && kind == Kind::Page {
            EmbedVerdict::Frame
        } else {
            EmbedVerdict::NoAnswer
        };
        if !response.status().is_success() || kind == Kind::Other || is_packed(response.headers()) {
            return verdict.into();
        }
        let mut body = Vec::new();
        // What has come by then is enough for a title.
        let _ = timeout_at(end - title::TIME, read(&mut response, &mut body)).await;
        let charset = title::charset(response.headers());
        let found = tauri::async_runtime::spawn_blocking(move || match kind {
            Kind::Page => title::of_page(&body, charset.as_deref()),
            _ => title::of_json(&body),
        });
        let title = timeout_at(end, found).await;
        EmbedAnswer {
            verdict,
            title: title.ok().and_then(Result::ok).flatten(),
        }
    }

    /// The last answer after the redirects. Every step is checked like the first one.
    async fn ask(&self, mut url: Url) -> Result<Response, EmbedVerdict> {
        crate::updates::net::provide_tls();
        let aim = Arc::new(Aim::default());
        let agent = concat!(
            "Mozilla/5.0 (compatible; TabulaDesktop/",
            env!("CARGO_PKG_VERSION"),
            ")"
        );
        let builder = Client::builder()
            .user_agent(agent)
            .https_only(true)
            .redirect(Policy::none())
            .referer(false)
            .dns_resolver(Names {
                asking: self.clone(),
                aim: aim.clone(),
            });
        #[cfg(test)]
        let builder = match self.certificate.clone() {
            Some(certificate) => builder.no_proxy().tls_certs_only([certificate]),
            None => builder.no_proxy(),
        };
        let client = builder.build().map_err(|_| EmbedVerdict::NoAnswer)?;
        for _ in 0..=REDIRECTS {
            if url.scheme() != "https" {
                return Err(EmbedVerdict::NoAnswer);
            }
            if self.refuses(&url) {
                return Err(EmbedVerdict::Local);
            }
            if url.set_username("").is_err() || url.set_password(None).is_err() {
                return Err(EmbedVerdict::NoAnswer);
            }
            let host = url.host_str().unwrap_or_default();
            host.clone_into(&mut aim.host.lock().unwrap_or_else(PoisonError::into_inner));
            // Nothing is unpacked: a small answer cannot become a large one.
            let request = client.get(url.clone()).header(ACCEPT_ENCODING, "identity");
            let response = request.send().await.map_err(|_| {
                if aim.was_local.load(Ordering::Relaxed) {
                    EmbedVerdict::Local
                } else {
                    EmbedVerdict::NoAnswer
                }
            })?;
            let next = response.headers().get(LOCATION);
            let Some(next) = next.filter(|_| response.status().is_redirection()) else {
                return Ok(response);
            };
            let next = next.to_str().ok().and_then(|next| url.join(next).ok());
            url = next.ok_or(EmbedVerdict::NoAnswer)?;
        }
        Err(EmbedVerdict::NoAnswer)
    }
}

async fn read(response: &mut Response, body: &mut Vec<u8>) {
    while let Ok(Some(piece)) = response.chunk().await {
        let room = LONGEST - body.len();
        body.extend_from_slice(&piece[..piece.len().min(room)]);
        if body.len() == LONGEST {
            return;
        }
    }
}

/// Finds the addresses of a name, and refuses it when one of them is local. The connection goes to exactly these addresses, so a second,
/// different answer of the name server comes too late.
struct Names {
    asking: Asking,
    aim: Arc<Aim>,
}

#[derive(Default)]
struct Aim {
    /// The site that is being asked. Any other name is the system's proxy, which may well stand in the school's own network.
    host: Mutex<String>,
    was_local: AtomicBool,
}

impl Resolve for Names {
    fn resolve(&self, name: Name) -> Resolving {
        let (asking, aim) = (self.asking.clone(), self.aim.clone());
        Box::pin(async move {
            let found = tauri::async_runtime::spawn_blocking(move || -> std::io::Result<_> {
                let found = asking.look_up(name.as_str())?;
                let is_site =
                    *aim.host.lock().unwrap_or_else(PoisonError::into_inner) == name.as_str();
                if is_site && found.iter().any(|at| asking.refuses_address(at.ip())) {
                    aim.was_local.store(true, Ordering::Relaxed);
                    return Err(std::io::ErrorKind::PermissionDenied.into());
                }
                Ok(found)
            });
            Ok(Box::new(found.await??.into_iter()) as Addrs)
        })
    }
}

/// Names that lead into the student's own network or computer by themselves. `local-addresses.json` of the tests is for this and the
/// interface, which must not frame such an address either.
fn is_local(url: &Url) -> bool {
    let Some(name) = url.domain() else {
        return address_of(url).is_none_or(|ip| !is_public(ip));
    };
    let name = name.trim_end_matches('.');
    let ends = |end: &str| {
        name.strip_suffix(end)
            .is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
    };
    !name.contains('.')
        || ["localhost", "local", "internal", "home.arpa"]
            .into_iter()
            .any(ends)
}

fn address_of(url: &Url) -> Option<IpAddr> {
    let host = url.host_str()?;
    host.trim_matches(['[', ']']).parse().ok()
}

fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => is_public_v6(ip),
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    // 0/8 is "this network", 100.64/10 shared by a provider, from 224 on multicast and reserved.
    let is_special = a == 0 || (a == 100 && (64..128).contains(&b)) || a >= 224;
    !(is_special || ip.is_loopback() || ip.is_private() || ip.is_link_local())
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    let parts = ip.segments();
    let v4 = |high: u16, low: u16| {
        let ([a, b], [c, d]) = (high.to_be_bytes(), low.to_be_bytes());
        is_public_v4(Ipv4Addr::new(a, b, c, d))
    };
    match parts {
        // ::, ::1, and IPv4 inside IPv6: compatible, mapped, translated (64:ff9b::/96) and 6to4.
        [0, 0, 0, 0, 0, 0 | 0xffff, high, low] | [0x64, 0xff9b, 0, 0, 0, 0, high, low] => {
            v4(high, low)
        }
        [0x2002, high, low, ..] => v4(high, low),
        // Only 2000::/3 is given out for the internet; Teredo in it hides an IPv4 address.
        [first, second, ..] => first & 0xe000 == 0x2000 && (first, second) != (0x2001, 0),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Page,
    /// What a video site says about a video (oEmbed).
    Json,
    Other,
}

impl Kind {
    fn of(headers: &HeaderMap) -> Kind {
        let value = headers.get(CONTENT_TYPE).map(|value| value.as_bytes());
        let value = String::from_utf8_lossy(value.unwrap_or_default());
        let kind = value.split(';').next().unwrap_or_default().trim();
        match kind.to_ascii_lowercase().as_str() {
            "text/html" | "application/xhtml+xml" => Kind::Page,
            "application/json" => Kind::Json,
            _ => Kind::Other,
        }
    }
}

/// Some servers pack an answer although they were asked not to. Then there is no title.
fn is_packed(headers: &HeaderMap) -> bool {
    headers
        .get_all(CONTENT_ENCODING)
        .iter()
        .any(|value| !value.as_bytes().eq_ignore_ascii_case(b"identity"))
}

/// All values of a header, separated by commas as HTTP means it.
fn values(headers: &HeaderMap, name: &str) -> Vec<String> {
    let all = headers.get_all(name).iter();
    all.flat_map(|value| {
        let value = String::from_utf8_lossy(value.as_bytes()).to_ascii_lowercase();
        value
            .split(',')
            .map(|part| part.trim().to_owned())
            .collect::<Vec<_>>()
    })
    .collect()
}

/// As the browser decides it for a page of `http://tauri.localhost` (EDITOR §2.4).
fn refuses_frames(headers: &HeaderMap) -> bool {
    let policies = values(headers, "content-security-policy");
    let mut ancestors = policies
        .iter()
        .filter_map(|policy| {
            let mut directives = policy.split(';').map(str::split_ascii_whitespace);
            directives
                .find_map(|mut words| (words.next() == Some("frame-ancestors")).then_some(words))
        })
        .peekable();
    if ancestors.peek().is_some() {
        return !ancestors
            .all(|mut sources| sources.any(|source| source == "*" || source == "http:"));
    }
    let options: BTreeSet<_> = values(headers, "x-frame-options").into_iter().collect();
    let has = |name: &str| options.contains(name);
    has("deny") || has("sameorigin") || (options.len() > 1 && has("allowall"))
}

/// Whether the web view itself may go there. Windows asks only about the app's own page; macOS asks about the frames in it too, without
/// saying so, and there their `sandbox` keeps them from the top.
pub fn may_go(url: &Url, is_mac: bool, is_dev: bool) -> bool {
    let origin = url.origin().ascii_serialization();
    let is_app = if is_mac {
        url.scheme() == "tauri" && url.host_str() == Some("localhost")
    } else {
        origin == "http://tauri.localhost"
    };
    let is_frame = is_mac
        && (matches!(url.scheme(), "https" | crate::files::protocol::SCHEME)
            || url.as_str() == "about:blank");
    is_app || is_frame || (is_dev && origin == "http://localhost:5173")
}

/// What tells the app's page that a framed one wants to open this address. Other kinds than websites are dropped.
pub fn wanted(url: &Url) -> Option<String> {
    let url = crate::links::checked(url.as_str()).filter(|url| url.scheme() == "https")?;
    let detail = serde_json::to_string(url.as_str()).ok()?;
    Some(format!(
        "dispatchEvent(new CustomEvent('window-wanted', {{ detail: {detail} }}))"
    ))
}

#[cfg(test)]
mod tests;
