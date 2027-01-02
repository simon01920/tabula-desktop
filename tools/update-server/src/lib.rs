// SPDX-License-Identifier: AGPL-3.0-only
//! Test only: a local update host that can misbehave, and signers with throw-away keys. See the README.

use std::collections::HashMap;
use std::io::{Cursor, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use minisign::{KeyAlgorithm, KeyPair};
use serde_json::{Value, json};

/// How the server answers a path.
#[derive(Clone)]
pub enum Answer {
    File(Vec<u8>),
    Status(u16),
    Redirect(String),
    /// Announces the whole file and hangs up after so many bytes.
    Cut(Vec<u8>, usize),
    /// Sends so many bytes and then nothing more, without hanging up.
    Stall(Vec<u8>, usize),
    /// The file without a length; its end is the end of the connection.
    Unannounced(Vec<u8>),
    /// Takes the request and never answers.
    Silent,
    /// Bytes without end and without an announced length.
    Endless,
    /// The file in pieces of so many bytes, with a pause before each.
    Slow(Vec<u8>, usize, Duration),
    /// One for each request, from the end; the first one stays.
    Turns(Vec<Answer>),
}

#[derive(Default)]
struct Shared {
    answers: Mutex<HashMap<String, Answer>>,
    /// The first line and the headers of every request.
    requests: Mutex<Vec<String>>,
    stopped: AtomicBool,
}

/// Runs until it is dropped.
pub struct Server {
    address: SocketAddr,
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Server {
    pub fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a free port");
        let address = listener.local_addr().expect("address");
        let shared = Arc::new(Shared::default());
        let ours = shared.clone();
        let thread = thread::spawn(move || {
            let mut open = Vec::new();
            for stream in listener.incoming().flatten() {
                if ours.stopped.load(Ordering::Relaxed) {
                    break;
                }
                let ours = ours.clone();
                // A client that hangs up is an ordinary end.
                open.push(thread::spawn(move || drop(serve(&ours, stream))));
            }
            for thread in open {
                drop(thread.join());
            }
        });
        Server {
            address,
            shared,
            thread: Some(thread),
        }
    }

    pub fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.address)
    }

    /// From now on `path` is answered like this. A path without an answer gives 404.
    pub fn set(&self, path: &str, answer: Answer) {
        lock(&self.shared.answers).insert(path.to_owned(), answer);
    }

    /// Of `path`, so far.
    pub fn hits(&self, path: &str) -> usize {
        let start = format!("GET {path} ");
        let requests = lock(&self.shared.requests);
        requests
            .iter()
            .filter(|text| text.starts_with(&start))
            .count()
    }

    pub fn requests(&self) -> Vec<String> {
        lock(&self.shared.requests).clone()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.shared.stopped.store(true, Ordering::Relaxed);
        // Wakes the listener.
        drop(TcpStream::connect(self.address));
        if let Some(thread) = self.thread.take() {
            drop(thread.join());
        }
    }
}

fn serve(shared: &Shared, mut stream: TcpStream) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let mut request = Vec::new();
    let mut buffer = [0; 1024];
    while !request.ends_with(b"\r\n\r\n") {
        let count = stream.read(&mut buffer)?;
        if count == 0 {
            return Ok(());
        }
        request.extend_from_slice(&buffer[..count]);
    }
    let request = String::from_utf8_lossy(&request).into_owned();
    let path = request.split(' ').nth(1).unwrap_or_default().to_owned();
    lock(&shared.requests).push(request);
    let answer = match lock(&shared.answers).get_mut(&path) {
        Some(Answer::Turns(turns)) if turns.len() > 1 => turns.pop(),
        Some(Answer::Turns(turns)) => turns.first().cloned(),
        answer => answer.cloned(),
    };

    let wait = || {
        while !shared.stopped.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(5));
        }
    };
    let head = |stream: &mut dyn Write, length: usize| {
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
        )
    };
    match answer.unwrap_or(Answer::Status(404)) {
        Answer::File(bytes) => {
            // At once, so that a short file arrives together with its head.
            let mut all = Vec::new();
            head(&mut all, bytes.len())?;
            all.extend(bytes);
            stream.write_all(&all)?;
        }
        Answer::Status(code) => {
            write!(
                stream,
                "HTTP/1.1 {code} Test\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            )?;
        }
        Answer::Turns(_) => unreachable!("one of them was taken"),
        Answer::Redirect(to) => {
            write!(
                stream,
                "HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            )?;
        }
        Answer::Cut(bytes, after) => {
            head(&mut stream, bytes.len())?;
            stream.write_all(&bytes[..after])?;
        }
        Answer::Stall(bytes, after) => {
            head(&mut stream, bytes.len())?;
            stream.write_all(&bytes[..after])?;
            stream.flush()?;
            wait();
        }
        Answer::Unannounced(bytes) => {
            write!(stream, "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n")?;
            stream.write_all(&bytes)?;
        }
        Answer::Silent => wait(),
        Answer::Endless => {
            write!(stream, "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n")?;
            while !shared.stopped.load(Ordering::Relaxed) {
                stream.write_all(&[b'x'; 4096])?;
            }
        }
        Answer::Slow(bytes, size, pause) => {
            head(&mut stream, bytes.len())?;
            for piece in bytes.chunks(size) {
                if shared.stopped.load(Ordering::Relaxed) {
                    break;
                }
                thread::sleep(pause);
                stream.write_all(piece)?;
                stream.flush()?;
            }
        }
    }
    Ok(())
}

/// A throw-away key pair. It exists in memory only.
pub struct Key(KeyPair);

impl Key {
    #[allow(
        clippy::new_without_default,
        reason = "a new key every time is no default"
    )]
    pub fn new() -> Self {
        // Ed25519 as in the keys of the Tauri CLI; the other kind takes seconds to sign in a debug build.
        Key(KeyPair::generate_unencrypted_keypair(KeyAlgorithm::Ed25519).expect("key pair"))
    }

    /// As in a `.pub` file of the Tauri CLI.
    pub fn public(&self) -> String {
        STANDARD.encode(self.0.pk.to_box().expect("public key").to_string())
    }

    /// As in a `.sig` file of the Tauri CLI, which writes `version` for `--app-version`.
    pub fn sign(&self, bytes: &[u8], version: Option<&str>) -> String {
        let mut comment = "timestamp:1700000000\tfile:test".to_owned();
        if let Some(version) = version {
            comment.push_str(&format!("\tversion:{version}"));
        }
        let signed = minisign::sign(None, &self.0.sk, Cursor::new(bytes), Some(&comment), None);
        STANDARD.encode(signed.expect("signature").to_string())
    }
}

/// The systems a release is built for, as the manifest names them.
pub const TARGETS: [&str; 3] = ["windows-x86_64", "windows-aarch64", "darwin-aarch64"];

/// A manifest. `text` is what is signed; change any value to make an attack.
#[derive(Clone)]
pub struct Release {
    pub text: Value,
}

impl Release {
    /// One file for all systems.
    pub fn new(version: &str, sequence: i64, url: &str, file: &[u8], program: &Key) -> Self {
        let signature = program.sign(file, Some(version));
        let platforms: Value = TARGETS
            .map(|target| {
                (
                    target.to_owned(),
                    json!({ "url": url, "signature": signature }),
                )
            })
            .into_iter()
            .collect();
        let bytes: Value = TARGETS
            .map(|target| (target.to_owned(), json!(file.len())))
            .into_iter()
            .collect();
        Release {
            text: json!({
                "version": version,
                "pub_date": "2027-02-01T09:00:00Z",
                "platforms": platforms,
                "tabula": {
                    "kind": "tabula.update-manifest",
                    "channel": "stable",
                    "sequence": sequence,
                    "bytes": bytes,
                    "notes": { "en": ["Search is faster"], "sk": ["Rýchlejšie hľadanie"] },
                    "rollout": 100,
                    "withdrawn": [],
                    "securityMinimum": null,
                    "databaseSchema": 1000,
                    "manualOnly": false
                }
            }),
        }
    }

    /// The same with one value of the `tabula` part changed.
    pub fn with(mut self, name: &str, value: Value) -> Self {
        self.text["tabula"][name] = value;
        self
    }

    /// The published file.
    pub fn signed(&self, manifest: &Key) -> Vec<u8> {
        let text = self.text.to_string();
        let signature = manifest.sign(text.as_bytes(), None);
        envelope(&text, &signature)
    }
}

pub fn envelope(manifest: &str, signature: &str) -> Vec<u8> {
    json!({ "format": 1, "manifest": manifest, "signature": signature })
        .to_string()
        .into_bytes()
}
