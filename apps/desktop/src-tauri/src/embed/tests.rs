// SPDX-License-Identifier: AGPL-3.0-only
//! Against a server on this computer with a certificate of its own. No test asks a real website.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::AtomicUsize;
use std::thread;

use rcgen::CertifiedKey;
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use tauri::Manager;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{INVOKE_KEY, get_ipc_response, mock_builder};
use tauri::webview::InvokeRequest;

use super::*;
use crate::state::{AppState, Dev};

/// Answers `GET <path>` with the head and body of that name, over HTTPS for `localhost` names and 127.0.0.1.
struct Site {
    port: u16,
    certificate: reqwest::Certificate,
    /// Every request as it came, with its headers.
    asked: Arc<Mutex<Vec<String>>>,
    connections: Arc<AtomicUsize>,
}

type Answer = (String, Vec<u8>);

impl Site {
    fn new(answer: impl Fn(&str, u16) -> Answer + Send + Sync + 'static) -> Site {
        crate::updates::net::provide_tls();
        let names = ["site.example", "other.example", "127.0.0.1"].map(str::to_owned);
        let CertifiedKey { cert, signing_key } =
            rcgen::generate_simple_self_signed(names).expect("certificate");
        let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(signing_key.serialize_der()));
        #[allow(deprecated, reason = "with the provider of `provide_tls`")]
        let config = rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(vec![cert.der().clone()], key)
            .expect("server");
        let (config, answer) = (Arc::new(config), Arc::new(answer));
        let listener = TcpListener::bind("127.0.0.1:0").expect("port");
        let port = listener.local_addr().expect("address").port();
        let asked = Arc::new(Mutex::new(Vec::new()));
        let connections = Arc::new(AtomicUsize::new(0));
        let (log, count) = (asked.clone(), connections.clone());
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                count.fetch_add(1, Ordering::Relaxed);
                let (config, answer, log) = (config.clone(), answer.clone(), log.clone());
                thread::spawn(move || serve(stream, config, &*answer, &log, port));
            }
        });
        Site {
            port,
            certificate: reqwest::Certificate::from_der(cert.der()).expect("certificate"),
            asked,
            connections,
        }
    }

    fn asking(&self) -> Asking {
        let at = SocketAddr::from(([127, 0, 0, 1], 0));
        Asking {
            is_local_fine: true,
            certificate: Some(self.certificate.clone()),
            names: vec![("site.example", at), ("other.example", at)],
            time: None,
        }
    }

    fn url(&self, path: &str) -> Url {
        format!("https://site.example:{}{path}", self.port)
            .parse()
            .expect("address")
    }

    fn check(&self, path: &str) -> EmbedAnswer {
        ask(&self.asking(), self.url(path))
    }

    fn asked(&self) -> Vec<String> {
        self.asked.lock().expect("log").clone()
    }
}

fn ask(asking: &Asking, url: Url) -> EmbedAnswer {
    tauri::async_runtime::block_on(asking.check(url))
}

fn serve(
    mut stream: TcpStream,
    config: Arc<rustls::ServerConfig>,
    answer: &dyn Fn(&str, u16) -> Answer,
    log: &Mutex<Vec<String>>,
    port: u16,
) {
    let mut secure = rustls::ServerConnection::new(config).expect("connection");
    let mut stream = rustls::Stream::new(&mut secure, &mut stream);
    loop {
        let mut request = Vec::new();
        while !request.ends_with(b"\r\n\r\n") {
            let mut byte = [0];
            match stream.read(&mut byte) {
                Ok(1) => request.push(byte[0]),
                _ => return,
            }
        }
        let request = String::from_utf8_lossy(&request).into_owned();
        let path = request.split(' ').nth(1).expect("path").to_owned();
        log.lock().expect("log").push(request);
        let (head, body) = answer(&path, port);
        if head.is_empty() {
            thread::sleep(Duration::from_secs(3)); // silence
            return;
        }
        let is_endless = head.contains("X-Endless");
        let length = if is_endless {
            String::new()
        } else {
            format!("Content-Length: {}\r\n", body.len())
        };
        let head = format!("HTTP/1.1 {head}\r\n{length}\r\n");
        if stream.write_all(head.as_bytes()).is_err() || stream.write_all(&body).is_err() {
            return;
        }
        if is_endless {
            while stream.write_all(&[b' '; 4096]).is_ok() {}
            return;
        }
        let _ = stream.flush();
    }
}

const PAGE: &[u8] = b"<!doctype html><title>Tides</title>";

fn page(headers: &str) -> Answer {
    let headers: String = headers
        .lines()
        .map(|line| format!("\r\n{}", line.trim()))
        .collect();
    (
        format!("200 OK\r\nContent-Type: text/html; charset=utf-8{headers}"),
        PAGE.to_vec(),
    )
}

fn answer(verdict: EmbedVerdict, title: &str) -> EmbedAnswer {
    EmbedAnswer {
        verdict,
        title: (!title.is_empty()).then(|| title.to_owned()),
    }
}

#[test]
fn the_headers_decide_whether_a_page_may_stand_in_a_frame() {
    let cases = [
        (false, ""),
        (true, "X-Frame-Options: DENY"),
        (true, "X-Frame-Options: SameOrigin"),
        (false, "X-Frame-Options: ALLOWALL"),
        (false, "X-Frame-Options: whatever"),
        (false, "X-Frame-Options: allow-from https://a.example"),
        // One value, said twice.
        (true, "X-Frame-Options: deny\nX-Frame-Options: DENY"),
        (false, "X-Frame-Options: allowall, allowall"),
        (true, "X-Frame-Options: deny, whatever"),
        (true, "X-Frame-Options: allowall\nX-Frame-Options: whatever"),
        (false, "X-Frame-Options: one, two"),
        (true, "Content-Security-Policy: frame-ancestors 'none'"),
        (true, "Content-Security-Policy: frame-ancestors"),
        (
            true,
            "Content-Security-Policy: default-src 'self'; FRAME-ANCESTORS 'self' https://a.example",
        ),
        (true, "Content-Security-Policy: frame-ancestors https:"),
        (
            true,
            "Content-Security-Policy: frame-ancestors *.example.org",
        ),
        (false, "Content-Security-Policy: frame-ancestors *"),
        (
            false,
            "Content-Security-Policy: frame-ancestors 'self' http:",
        ),
        // Each policy must allow it, in one header or in two; of one policy only the first directive counts.
        (
            true,
            "Content-Security-Policy: frame-ancestors *, frame-ancestors 'none'",
        ),
        (
            true,
            "Content-Security-Policy: frame-ancestors *\nContent-Security-Policy: frame-ancestors 'self'",
        ),
        (
            false,
            "Content-Security-Policy: frame-ancestors *; frame-ancestors 'none'",
        ),
        // With them the older header does not count, without them it does.
        (
            false,
            "Content-Security-Policy: frame-ancestors *\nX-Frame-Options: DENY",
        ),
        (
            true,
            "Content-Security-Policy: default-src *\nX-Frame-Options: DENY",
        ),
        (
            false,
            "Content-Security-Policy-Report-Only: frame-ancestors 'none'",
        ),
    ];
    let site = Site::new(move |path, _| page(cases[path[1..].parse::<usize>().expect("number")].1));
    for (index, (is_refused, headers)) in cases.into_iter().enumerate() {
        let verdict = if is_refused {
            EmbedVerdict::Refused
        } else {
            EmbedVerdict::Frame
        };
        assert_eq!(
            site.check(&format!("/{index}")),
            answer(verdict, "Tides"),
            "{headers}"
        );
    }
}

#[test]
fn only_a_web_page_is_framed_and_only_its_first_part_is_read() {
    let site = Site::new(|path, _| match path {
        "/pdf" => (
            "200 OK\r\nContent-Type: application/pdf".into(),
            PAGE.to_vec(),
        ),
        "/untyped" => ("200 OK".into(), PAGE.to_vec()),
        "/gone" => (
            "404 Not Found\r\nContent-Type: text/html".into(),
            PAGE.to_vec(),
        ),
        "/gone-refused" => (
            "403 Forbidden\r\nContent-Type: text/html\r\nX-Frame-Options: DENY".into(),
            PAGE.to_vec(),
        ),
        "/xhtml" => (
            "200 OK\r\nContent-Type: Application/XHTML+xml".into(),
            PAGE.to_vec(),
        ),
        "/video.json" => (
            "200 OK\r\nContent-Type: application/json".into(),
            br#"{"title":"How\nbubbles rise","html":"<iframe>"}"#.to_vec(),
        ),
        "/bad.json" => (
            "200 OK\r\nContent-Type: application/json".into(),
            br#"{"title":["#.to_vec(),
        ),
        "/endless" => (
            "200 OK\r\nContent-Type: text/html\r\nX-Endless: 1".into(),
            PAGE.to_vec(),
        ),
        "/late" => (
            "200 OK\r\nContent-Type: text/html".into(),
            [vec![b' '; 512 * 1024], PAGE.to_vec()].concat(),
        ),
        "/just" => (
            "200 OK\r\nContent-Type: text/html".into(),
            [vec![b' '; 512 * 1024 - PAGE.len()], PAGE.to_vec()].concat(),
        ),
        // 1 GB of nothing packs into 1 MB. It is not unpacked at all.
        "/bomb" => (
            "200 OK\r\nContent-Type: text/html\r\nContent-Encoding: gzip".into(),
            PAGE.to_vec(),
        ),
        _ => (String::new(), Vec::new()),
    });
    let frame = |title| answer(EmbedVerdict::Frame, title);
    let nothing = |title| answer(EmbedVerdict::NoAnswer, title);
    for (path, wanted) in [
        ("/pdf", nothing("")),
        ("/untyped", nothing("")),
        ("/gone", nothing("")),
        ("/gone-refused", answer(EmbedVerdict::Refused, "")),
        ("/xhtml", frame("Tides")),
        ("/video.json", nothing("How bubbles rise")),
        ("/bad.json", nothing("")),
        ("/endless", frame("Tides")),
        ("/late", frame("")),
        ("/just", frame("Tides")),
        ("/bomb", frame("")),
    ] {
        assert_eq!(site.check(path), wanted, "{path}");
    }
    let mut quick = site.asking();
    quick.time = Some(Duration::from_millis(700));
    let begun = std::time::Instant::now();
    assert_eq!(ask(&quick, site.url("/silence")), nothing(""));
    assert!(
        begun.elapsed() < Duration::from_secs(2),
        "it waits for a silent server"
    );
    // Half a minute for the parser, if it were let: the looking ends with everything else.
    let hostile: String = (0..90_000).map(|n| format!("{n:x} ")).collect();
    let site = Site::new(move |_, _| {
        let page = format!("<title>Tides</title><p {hostile}>");
        (
            "200 OK\r\nContent-Type: text/html".into(),
            page.into_bytes(),
        )
    });
    let mut quick = site.asking();
    quick.time = Some(Duration::from_millis(1500));
    let begun = std::time::Instant::now();
    assert_eq!(ask(&quick, site.url("/")), frame("Tides"));
    assert!(
        begun.elapsed() < Duration::from_millis(1700),
        "the parser goes on after the end: {:?}",
        begun.elapsed()
    );
}

#[test]
fn it_says_nothing_about_the_student() {
    let site = Site::new(|_, _| page("Set-Cookie: seen=1"));
    site.check("/a?b=c");
    site.check("/a?b=c");
    let asked = site.asked();
    assert_eq!(asked.len(), 2, "one request each");
    for request in asked {
        let request = request.replace(&site.port.to_string(), "PORT");
        let (first, headers) = request.trim_end().split_once("\r\n").expect("headers");
        assert_eq!(first, "GET /a?b=c HTTP/1.1");
        let mut headers: Vec<_> = headers.split("\r\n").map(str::to_lowercase).collect();
        headers.sort();
        let agent = format!(
            "user-agent: mozilla/5.0 (compatible; tabuladesktop/{})",
            env!("CARGO_PKG_VERSION")
        );
        assert_eq!(
            headers,
            [
                "accept-encoding: identity",
                "accept: */*",
                "host: site.example:port",
                &*agent
            ]
        );
    }
}

#[test]
fn redirects_are_followed_five_times_and_checked_every_time() {
    let site = Site::new(|path, port| {
        let to = |target: &str| (format!("302 Found\r\nLocation: {target}"), Vec::new());
        match path.split_at(5) {
            ("/hop/", "0") => page("X-Frame-Options: DENY"),
            ("/hop/", rest) => to(&format!("/hop/{}", rest.parse::<u8>().expect("number") - 1)),
            ("/out/", "http") => to(&format!("http://site.example:{port}/hop/0")),
            ("/out/", "file") => to("file:///C:/Windows/win.ini"),
            ("/out/", "self") => to("http://tauri.localhost/"),
            ("/out/", "private") => to("https://10.0.0.1/"),
            ("/out/", "name") => to("https://x.localhost/"),
            ("/out/", "leads") => to(&format!("https://inside.example:{port}/hop/0")),
            ("/out/", "other") => to(&format!("https://who:what@other.example:{port}/hop/0")),
            _ => ("302 Found".into(), Vec::new()),
        }
    });
    // The last page decides, not the first.
    assert_eq!(site.check("/hop/5"), answer(EmbedVerdict::Refused, "Tides"));
    assert_eq!(
        site.check("/out/other"),
        answer(EmbedVerdict::Refused, "Tides")
    );
    assert!(
        !site
            .asked()
            .concat()
            .to_lowercase()
            .contains("authorization")
    );
    for path in [
        "/hop/6",
        "/out/http",
        "/out/file",
        "/out/self",
        "/out/nowhere",
    ] {
        assert_eq!(site.check(path), EmbedVerdict::NoAnswer.into(), "{path}");
    }
    let mut asking = site.asking();
    asking
        .names
        .push(("inside.example", ([192, 168, 0, 1], 0).into()));
    for path in ["/out/private", "/out/name", "/out/leads"] {
        assert_eq!(
            ask(&asking, site.url(path)),
            EmbedVerdict::Local.into(),
            "{path}"
        );
    }
}

#[test]
fn nothing_local_is_ever_contacted() {
    let list: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../tests/fixtures/local-addresses.json"
    ))
    .expect("JSON");
    let all = |key: &str| -> Vec<Url> {
        let list = list[key].as_array().expect("a list");
        list.iter()
            .map(|text| text.as_str().expect("text").parse().expect("address"))
            .collect()
    };
    for url in all("local") {
        assert!(is_local(&url), "{url}");
        assert_eq!(
            tauri::async_runtime::block_on(check(url.clone())).verdict,
            EmbedVerdict::Local,
            "{url}"
        );
    }
    for url in all("public") {
        assert!(!is_local(&url), "{url}");
    }

    // A name of the internet that leads here, as with DNS rebinding: looked up, and then not connected to.
    let site = Site::new(|_, _| page(""));
    let mut asking = site.asking();
    asking.is_local_fine = false;
    assert_eq!(ask(&asking, site.url("/")), EmbedVerdict::Local.into());
    let literal = format!("https://127.0.0.1:{}/", site.port);
    assert_eq!(
        ask(&asking, literal.parse().expect("address")),
        EmbedVerdict::Local.into()
    );
    assert_eq!(site.connections.load(Ordering::Relaxed), 0);
    // The same with the rule off, so that the server and the test are known to work.
    assert_eq!(site.check("/").verdict, EmbedVerdict::Frame);
    assert_eq!(site.connections.load(Ordering::Relaxed), 1);
}

#[test]
fn a_wrong_certificate_is_no_answer() {
    let (site, other) = (Site::new(|_, _| page("")), Site::new(|_, _| page("")));
    let mut asking = site.asking();
    asking.certificate = Some(other.certificate.clone());
    assert_eq!(ask(&asking, site.url("/")), EmbedVerdict::NoAnswer.into());
    asking.certificate = None;
    assert_eq!(
        ask(&asking, site.url("/")),
        EmbedVerdict::NoAnswer.into(),
        "the system's own list"
    );
    // For another name than it was made for.
    let mut asking = site.asking();
    asking
        .names
        .push(("wrong.example", ([127, 0, 0, 1], 0).into()));
    let wrong = format!("https://wrong.example:{}/", site.port);
    assert_eq!(
        ask(&asking, wrong.parse().expect("address")),
        EmbedVerdict::NoAnswer.into()
    );
    assert!(site.asked().is_empty(), "no request was sent");
}

#[test]
fn titles_are_read_as_a_browser_reads_them() {
    let page = |html: &str| title::of_page(html.as_bytes(), None);
    let some = |text: &str| Some(text.to_owned());
    assert_eq!(
        page("<title>\n  Rýchlosť   fotosyntézy &amp; sve&#116;lo\n</title>"),
        some("Rýchlosť fotosyntézy & svetlo")
    );
    assert_eq!(
        page("<title>Page</title><meta content='Shared &quot;name&quot;' property=og:title>"),
        some("Shared \"name\"")
    );
    assert_eq!(
        page("<title>Page</title><meta property=og:title content=' '>"),
        some("Page")
    );
    assert_eq!(
        page(
            "<script>'<title>no</title>'</script><!-- <title>no</title> --><title>A <b>bold</b> one</title><svg><title>no</title></svg>"
        ),
        some("A <b>bold</b> one")
    );
    assert_eq!(
        page("<title>a\u{202e}gro.knab\u{2066}\u{7}b</title>"),
        some("a gro.knab b")
    );
    assert_eq!(page("<title>half"), some("half"));
    for nothing in [
        "",
        "<title></title>",
        "<title> \u{200e} </title>",
        "no page",
    ] {
        assert_eq!(page(nothing), None, "{nothing}");
    }
    let long = format!("<title>{}👩</title>", "a".repeat(299));
    assert_eq!(page(&long).expect("title").len(), 299, "no half character");

    let czech = b"<title>\x8alechtic\xf9v \x9e\xe1k</title>"; // windows-1250
    assert_eq!(
        title::of_page(czech, Some("windows-1250")),
        some("Šlechticův žák")
    );
    assert_eq!(
        title::of_page(czech, Some("iso-8859-99")),
        None,
        "an unknown one"
    );
    assert_eq!(title::of_page(czech, None), None, "not UTF-8");
    for meta in [
        "<meta charset=\"windows-1250\">",
        "<META http-equiv=Content-Type content='text/html; charset=windows-1250'>",
    ] {
        let named = [meta.as_bytes(), czech].concat();
        assert_eq!(
            title::of_page(&named, None),
            some("Šlechticův žák"),
            "{meta}"
        );
        assert_eq!(
            title::of_page(&named, Some("utf-8")),
            None,
            "the header wins"
        );
        let late = [&[b' '; 1024][..], &named].concat();
        assert_eq!(title::of_page(&late, None), None, "too late to count");
    }
    let wide: Vec<u8> = "\u{feff}<title>Šlechtic</title>"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    assert_eq!(
        title::of_page(&wide, None),
        some("Šlechtic"),
        "a byte order mark"
    );
    assert_eq!(page("<meta charset=utf-16><title>Žák</title>"), some("Žák"));
}

#[test]
fn the_web_view_stays_where_it_is() {
    let to = |text: &str| text.parse::<Url>().expect("address");
    for (text, windows, mac) in [
        ("http://tauri.localhost/page/1?x#y", true, false),
        ("tauri://localhost/", false, true),
        ("https://tauri.localhost/", false, true),
        ("https://example.org/", false, true),
        ("about:blank", false, true),
        ("tabula-file://localhost/1", false, true),
        ("http://tabula-file.localhost/1", false, false),
        ("http://tauri.localhost.example.org/", false, false),
        ("http://tauri.localhost:81/", false, false),
        ("http://example.org/", false, false),
        ("http://localhost:5173/", false, false),
        ("file:///C:/x", false, false),
        ("data:text/html,x", false, false),
        ("javascript:alert(1)", false, false),
    ] {
        assert_eq!(
            (
                may_go(&to(text), false, false),
                may_go(&to(text), true, false)
            ),
            (windows, mac),
            "{text}"
        );
    }
    assert!(
        may_go(&to("http://localhost:5173/"), false, true),
        "pnpm tauri dev"
    );

    assert_eq!(
        wanted(&to("https://example.org/');alert(\"1\")//")).as_deref(),
        Some(
            r#"dispatchEvent(new CustomEvent('window-wanted', { detail: "https://example.org/');alert(%221%22)//" }))"#
        )
    );
    for no in [
        "http://example.org/",
        "file:///C:/x",
        "tabula://x",
        "mailto:a@example.org",
        "about:blank",
        "https://a:b@example.org/",
    ] {
        assert_eq!(wanted(&to(no)), None, "{no}");
    }
}

/// On Windows a framed site finds the invoke key (`wry` runs the start-up scripts in every frame), so what protects is the origin that
/// the browser writes into the request. Everything here is the app's real list of permissions.
#[test]
fn a_framed_site_reaches_no_command_even_with_the_key() {
    let dev = Dev {
        fixture: Some("empty".into()),
        ..Dev::default()
    };
    let directory = tempfile::tempdir().expect("directory");
    let app = mock_builder()
        .register_uri_scheme_protocol(
            crate::files::protocol::SCHEME,
            |_, _| -> tauri::http::Response<Vec<u8>> { unreachable!("nobody asks") },
        )
        .invoke_handler(crate::commands::handler())
        .build(crate::context())
        .expect("app");
    app.manage(AppState::open(directory.path(), dev));
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .expect("window");
    let call = |command: &str, from: &str| {
        get_ipc_response(
            &window,
            InvokeRequest {
                cmd: command.into(),
                callback: CallbackFn(0),
                error: CallbackFn(1),
                url: from.parse().expect("address"),
                body: InvokeBody::default(),
                headers: HeaderMap::new(),
                invoke_key: INVOKE_KEY.into(),
            },
        )
        .map(drop)
        .map_err(|error| error.to_string())
    };
    let own = if cfg!(windows) {
        "http://tauri.localhost"
    } else {
        "tauri://localhost"
    };
    assert_eq!(call("app_info", own), Ok(()), "the app's own page");

    let build = include_str!("../../build.rs");
    let commands: Vec<_> = build
        .lines()
        .filter_map(|line| line.trim().strip_prefix('"')?.strip_suffix("\","))
        .chain([
            "plugin:event|listen",
            "plugin:event|emit",
            "plugin:window|close",
            "plugin:webview|create_webview_window",
            "plugin:updater|check",
            "no_such_command",
        ])
        .collect();
    assert!(commands.len() > 100 && commands.contains(&"embed_check"));
    for command in commands {
        for from in [
            "https://hostile.example",
            "http://hostile.example",
            "https://tauri.localhost",
            "http://tauri.localhost.example",
            "http://ipc.localhost",
            "https://tabula-file.localhost",
        ] {
            let error = call(command, from).expect_err(command);
            assert!(
                error.contains("not allowed"),
                "{command} from {from}: {error}"
            );
        }
    }
    // The one command that Tauri does not check hands out what a `Channel` keeps. We have none.
    for source in crate_sources() {
        let text = std::fs::read_to_string(&source).expect("source");
        assert!(
            !text.contains(concat!("ipc::", "Channel")),
            "{}",
            source.display()
        );
    }
    app.state::<AppState>().close();
}

fn crate_sources() -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    let mut open = vec![std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(directory) = open.pop() {
        for entry in std::fs::read_dir(directory).expect("directory") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                open.push(path);
            } else if path.extension().is_some_and(|end| end == "rs") {
                found.push(path);
            }
        }
    }
    assert!(found.len() > 20);
    found
}

/// Review, 2027-01-01. The parser compares each attribute of a tag with all before it, and it runs after the 5 seconds were counted.
#[test]
fn review_a_hostile_page_costs_little_time() {
    let attributes: String = (0..90_000).map(|n| format!("{n:x} ")).collect();
    let nested = "<div>".repeat(100_000);
    for (name, html) in [
        ("one tag with many attributes", format!("<p {attributes}>")),
        (
            "one long attribute",
            format!("<p a=\"{}\">", "&amp;".repeat(100_000)),
        ),
        ("nested", nested),
        ("open comment", format!("<!--{}", "-<!".repeat(170_000))),
        ("open title", format!("<title>{}", "</titl".repeat(85_000))),
    ] {
        let html = &html.as_bytes()[..html.len().min(LONGEST)];
        let begun = std::time::Instant::now();
        let _ = title::of_page(html, None);
        println!("{name}: {} bytes, {:?}", html.len(), begun.elapsed());
        assert!(
            begun.elapsed() < Duration::from_secs(2),
            "{name}: {:?}",
            begun.elapsed()
        );
    }
}

/// Review, 2027-01-01. A dot at the end, capitals and letters outside ASCII do not get a name past the look at its addresses.
#[test]
fn review_every_spelling_of_a_name_is_looked_at() {
    let site = Site::new(|_, _| page(""));
    let mut asking = site.asking();
    asking.is_local_fine = false;
    let here = SocketAddr::from(([127, 0, 0, 1], 0));
    for name in [
        "site.example.",
        "xn--bcher-kva.example",
        "xn--bcher-kva.example.",
    ] {
        asking.names.push((name, here));
    }
    for host in [
        "SITE.example",
        "site.example.",
        "bücher.example",
        "BÜCHER.example.",
        "site%2Eexample",
    ] {
        let url: Url = format!("https://{host}:{}/", site.port)
            .parse()
            .expect("address");
        assert_eq!(ask(&asking, url), EmbedVerdict::Local.into(), "{host}");
    }
    assert_eq!(site.connections.load(Ordering::Relaxed), 0);
}
