// SPDX-License-Identifier: AGPL-3.0-only
//! The two requests of the updater: the manifest, which the app fetches itself, and the file, which the plugin does.
//! Dictionary packs (`packs/`) come through the same client and [`fetch`].

use std::time::Duration;

use reqwest::redirect::Policy;
use reqwest::{Client, ClientBuilder, StatusCode, Url};
use tauri_plugin_updater::{Error, Update};
use tokio::sync::oneshot;
use tokio::time::{sleep, timeout};

use super::status::UpdateError;

/// Of a manifest.
const LONGEST: usize = 256 * 1024;
const REDIRECTS: usize = 5;

#[derive(Clone, Copy)]
pub struct Limits {
    pub connect: Duration,
    /// The whole manifest.
    pub manifest: Duration,
    /// The whole manifest, when the student waits for the app to close.
    pub last_look: Duration,
    /// Of one attempt to download, whatever its size, and what is added for the size.
    pub attempt: Duration,
    /// Bytes per second.
    pub slowest: u32,
    /// Between two attempts of one download.
    pub pause: Duration,
}

impl Limits {
    pub const NORMAL: Limits = Limits {
        connect: Duration::from_secs(10),
        manifest: Duration::from_secs(15),
        last_look: Duration::from_secs(3),
        attempt: Duration::from_secs(2 * 60),
        slowest: 32 * 1024,
        pause: Duration::from_secs(3),
    };

    /// For the whole of one attempt. There is no limit for silence: security software that scans web traffic can hold an
    /// answer back until it is complete (seen with HTTP on one computer), so silence says nothing about the connection.
    /// `bytes` is signed, so nobody can stretch this.
    // To be measured before the first release, on real HTTPS with 40 MB, with and without such scanning: time to the first
    // byte and between pieces.
    pub fn budget(self, bytes: usize) -> Duration {
        self.attempt + Duration::from_secs_f64(bytes as f64 / f64::from(self.slowest))
    }
}

/// Which addresses may be used: HTTPS, also after a redirect.
#[derive(Clone, Copy)]
pub struct Transport {
    pub limits: Limits,
    /// Tests, installed builds made for tests, and debug builds with a switch for it also talk to a server on this computer.
    /// Not in any build for users.
    #[cfg(any(test, debug_assertions, feature = "dev-switches"))]
    pub is_local: bool,
}

impl Transport {
    fn is_local(self) -> bool {
        #[cfg(any(test, debug_assertions, feature = "dev-switches"))]
        return self.is_local;
        #[cfg(not(any(test, debug_assertions, feature = "dev-switches")))]
        false
    }

    pub fn allows(self, url: &Url) -> bool {
        let is_ours = url.scheme() == "http" && url.host_str() == Some("127.0.0.1");
        url.scheme() == "https" || (self.is_local() && is_ours)
    }

    /// The same rules for both requests.
    pub fn configure(self, builder: ClientBuilder) -> ClientBuilder {
        let policy = Policy::custom(move |attempt| {
            if attempt.previous().len() > REDIRECTS {
                attempt.error("too many redirects")
            } else if !self.allows(attempt.url()) {
                attempt.error("a redirect away from HTTPS")
            } else {
                attempt.follow()
            }
        });
        let builder = builder
            .connect_timeout(self.limits.connect)
            .https_only(!self.is_local())
            .redirect(policy);
        if self.is_local() {
            builder.no_proxy()
        } else {
            builder
        }
    }

    pub fn client(self) -> Result<Client, UpdateError> {
        provide_tls();
        // No version: the check tells nobody what is installed here.
        let builder = Client::builder().user_agent("tabula-desktop");
        self.configure(builder)
            .build()
            .map_err(|_| UpdateError::Internal)
    }
}

/// Before the first client. Fails only if it was done before.
pub fn provide_tls() {
    #[allow(
        deprecated,
        reason = "the provider the updater plugin itself installs in its `check`"
    )]
    let provider = rustls::crypto::ring::default_provider();
    let _ = provider.install_default();
}

/// Nobody answered. A refused certificate is something else: waiting does not help.
fn is_offline(error: &reqwest::Error) -> bool {
    type Any = dyn std::error::Error + 'static;
    fn inner(error: &Any) -> Option<&Any> {
        // The `source` of an I/O error leaves out the error it holds itself.
        match error.downcast_ref::<std::io::Error>() {
            Some(error) => error.get_ref().map(|inner| inner as &Any),
            None => error.source(),
        }
    }
    let first: &Any = error;
    let mut chain = std::iter::successors(Some(first), |&error| inner(error));
    error.is_connect() && !chain.any(|error| error.is::<rustls::Error>())
}

/// `None`: there is no such file.
pub async fn manifest(
    client: &Client,
    url: &str,
    limit: Duration,
) -> Result<Option<String>, UpdateError> {
    let Some(text) = fetch(client, url, LONGEST, limit, |_| {}).await? else {
        return Ok(None);
    };
    let text = String::from_utf8(text).map_err(|_| UpdateError::Server)?;
    Ok(Some(text))
}

/// At most `longest` bytes; one more is an error at once, whatever length was announced. `None`: there is no such file.
pub async fn fetch(
    client: &Client,
    url: &str,
    longest: usize,
    limit: Duration,
    mut progress: impl FnMut(usize),
) -> Result<Option<Vec<u8>>, UpdateError> {
    let fetch = async {
        let failed = |error: reqwest::Error| {
            if is_offline(&error) {
                UpdateError::Offline
            } else {
                UpdateError::Server
            }
        };
        let response = client.get(url).send().await.map_err(failed)?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let mut response = response.error_for_status().map_err(failed)?;
        // A redirect that is not followed (to `file:`) comes back as it is, and is no file.
        if response.status() != StatusCode::OK {
            return Err(UpdateError::Server);
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(failed)? {
            if bytes.len() + chunk.len() > longest {
                return Err(UpdateError::Server);
            }
            bytes.extend_from_slice(&chunk);
            progress(bytes.len());
        }
        Ok(Some(bytes))
    };
    timeout(limit, fetch)
        .await
        .unwrap_or(Err(UpdateError::Server))
}

/// The whole file, checked by the plugin: its signature, and that it was signed for the announced version.
pub async fn file(
    update: &Update,
    bytes: usize,
    limit: Duration,
    mut progress: impl FnMut(usize),
) -> Result<Vec<u8>, UpdateError> {
    // The plugin cannot be stopped from inside; dropping its work ends it.
    let (stop, stopped) = oneshot::channel();
    let mut stop = Some(stop);
    let mut done = 0;
    let download = update.download(
        |chunk, announced| {
            done += chunk;
            let is_wrong = announced.is_some_and(|length| length != bytes as u64);
            if done > bytes || is_wrong {
                if let Some(stop) = stop.take() {
                    let _ = stop.send(());
                }
            } else {
                progress(done);
            }
        },
        || {},
    );
    let found = tokio::select! {
        biased;
        Ok(()) = stopped => Err(UpdateError::Download),
        () = sleep(limit) => Err(UpdateError::Download),
        found = download => match found {
            Ok(file) if file.len() == bytes => Ok(file),
            Ok(_) => Err(UpdateError::Download),
            Err(Error::Reqwest(error)) if is_offline(&error) => Err(UpdateError::Offline),
            Err(Error::Reqwest(_) | Error::Network(_)) => Err(UpdateError::Download),
            Err(_) => Err(UpdateError::Verification),
        },
    };
    // A file of another size is a broken download, whatever its signature: it can be complete, and refused, before anybody
    // saw its size, and not every answer announces one.
    if stop.is_none() || (matches!(found, Err(UpdateError::Verification)) && done != bytes) {
        return Err(UpdateError::Download);
    }
    found
}
